const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
// A damaged trace; obstructions and the border around the board are 0, connecting nowhere
const DAMAGED: u8 = 16;

/// The sides a tile connects to, or `DAMAGED`
fn tile_mask(tile: u8) -> u8 {
    match tile {
        b'|' => UP | DOWN,
        b'-' => LEFT | RIGHT,
        b'F' => DOWN | RIGHT,
        b'7' => DOWN | LEFT,
        b'L' => UP | RIGHT,
        b'J' => UP | LEFT,
        b'.' => DAMAGED,
        _ => 0,
    }
}

// Base print time of each trace, indexed by the sides it connects
const BASE_PRINT_TIME: [u64; 16] = {
    let mut times = [0; 16];
    times[(UP | DOWN) as usize] = 2;
    times[(LEFT | RIGHT) as usize] = 3;
    times[(DOWN | RIGHT) as usize] = 5;
    times[(DOWN | LEFT) as usize] = 7;
    times[(UP | RIGHT) as usize] = 11;
    times[(UP | LEFT) as usize] = 13;
    times
};

const SHAPES: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    DOWN | RIGHT,
    DOWN | LEFT,
    UP | RIGHT,
    UP | LEFT,
];

struct Board {
    // Each tile's mask, with a blocked border so that every tile has 4 neighbors
    grid: Vec<u8>,
    stride: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let bytes = input.as_bytes();
        let width = bytes.iter().position(|&byte| byte == b'\n').unwrap();
        let height = bytes.len().div_ceil(width + 1);
        let stride = width + 2;
        let mut grid = vec![0; stride * (height + 2)];
        for (row, line) in bytes.chunks(width + 1).enumerate() {
            for (col, &tile) in line[..width].iter().enumerate() {
                grid[(row + 1) * stride + col + 1] = tile_mask(tile);
            }
        }
        Self { grid, stride }
    }

    /// For each side of a tile: the side, the neighbor's side facing back, and the neighbor
    fn neighbors(&self, index: usize) -> [(u8, u8, usize); 4] {
        [
            (UP, DOWN, index - self.stride),
            (DOWN, UP, index + self.stride),
            (LEFT, RIGHT, index - 1),
            (RIGHT, LEFT, index + 1),
        ]
    }

    /// Fills every damaged trace whose shape is forced, returning the ones left in grid order
    fn deduce(&mut self) -> Vec<usize> {
        // Damaged traces to check, each queued at most once at a time
        let mut queue: Vec<usize> = (0..self.grid.len())
            .filter(|&index| self.grid[index] == DAMAGED)
            .collect();
        let mut queued: Vec<bool> = self.grid.iter().map(|&tile| tile == DAMAGED).collect();
        while let Some(index) = queue.pop() {
            queued[index] = false;
            // Sides that can connect, and the ones a neighboring trace already points into
            let mut sides = 0;
            let mut pointed = 0;
            for (side, opposite, neighbor) in self.neighbors(index) {
                let tile = self.grid[neighbor];
                if tile & opposite != 0 {
                    pointed |= side;
                    sides |= side;
                } else if tile == DAMAGED {
                    sides |= side;
                }
            }
            let deduced = if pointed.count_ones() == 2 {
                pointed
            } else if sides.count_ones() == 2 {
                sides
            } else {
                continue;
            };
            self.grid[index] = deduced;
            // Only the damaged neighbors can learn something from this tile
            for (_, _, neighbor) in self.neighbors(index) {
                if self.grid[neighbor] == DAMAGED && !queued[neighbor] {
                    queued[neighbor] = true;
                    queue.push(neighbor);
                }
            }
        }
        (0..self.grid.len())
            .filter(|&index| self.grid[index] == DAMAGED)
            .collect()
    }

    /// Whether a trace connecting `sides` at `index` agrees with every neighbor already known
    fn fits(&self, index: usize, sides: u8) -> bool {
        self.neighbors(index)
            .into_iter()
            .all(|(side, opposite, neighbor)| match self.grid[neighbor] {
                DAMAGED => true,
                tile => (sides & side != 0) == (tile & opposite != 0),
            })
    }

    /// The neighbor of `index` on `side`
    fn step(&self, index: usize, side: u8) -> usize {
        match side {
            UP => index - self.stride,
            DOWN => index + self.stride,
            LEFT => index - 1,
            _ => index + 1,
        }
    }

    /// Whether the tile at `index` closed a loop that leaves out some of the `trace_count` traces
    fn closes_short_loop(&self, index: usize, trace_count: usize) -> bool {
        let sides = self.grid[index];
        let ends = [UP, DOWN, LEFT, RIGHT]
            .into_iter()
            .filter(|&side| sides & side != 0)
            .map(|side| self.step(index, side));
        // Only a tile joining two traces can close a loop
        if ends.clone().any(|end| self.grid[end] == DAMAGED) {
            return false;
        }
        let (mut previous, mut current) = (index, ends.min().unwrap());
        let mut length = 1;
        while current != index {
            if self.grid[current] == DAMAGED {
                return false;
            }
            let current_sides = self.grid[current];
            let next = [UP, DOWN, LEFT, RIGHT]
                .into_iter()
                .filter(|&side| current_sides & side != 0)
                .map(|side| self.step(current, side))
                .find(|&next| next != previous)
                .unwrap();
            (previous, current) = (current, next);
            length += 1;
        }
        length != trace_count
    }

    /// Tries every fitting shape for `damaged[0]`, then the rest, undoing on dead ends and on
    /// loops that leave traces out
    fn backtrack(&mut self, damaged: &[usize], trace_count: usize) -> bool {
        let Some((&index, rest)) = damaged.split_first() else {
            return true;
        };
        for sides in SHAPES {
            if self.fits(index, sides) {
                self.grid[index] = sides;
                if !self.closes_short_loop(index, trace_count) && self.backtrack(rest, trace_count)
                {
                    return true;
                }
            }
        }
        self.grid[index] = DAMAGED;
        false
    }

    fn print_time(&self) -> u64 {
        (0..self.grid.len())
            .map(|index| {
                let (row, col) = (index / self.stride, index % self.stride);
                BASE_PRINT_TIME[self.grid[index] as usize & 15]
                    * (row as u64 + 1000 * (col as u64).saturating_sub(1))
            })
            .sum()
    }
}

pub fn part1(input: &str) -> u64 {
    let mut board = Board::parse(input);
    board.deduce();
    board.print_time()
}

pub fn part2(input: &str) -> u64 {
    let mut board = Board::parse(input);
    let damaged = board.deduce();
    let trace_count = board
        .grid
        .iter()
        .filter(|&&tile| tile & (UP | DOWN | LEFT | RIGHT | DAMAGED) != 0)
        .count();
    assert!(
        board.backtrack(&damaged, trace_count),
        "no way to fill the damaged traces"
    );
    board.print_time()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 290521);
        assert_eq!(part1("F-7\n|#|\nL-J\n"), 50104);
        assert_eq!(
            part1(indoc! {"
                ..........
                .|.F..|...
                ..|....-..
                ...L.F-..J
                L...#...-.
                .....-...|
                ..7#L..|..
                |.........
                ..||..-.-.
                ..........
            "}),
            1853455
        );
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 8013614396);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 662985);
        assert_eq!(
            part2(indoc! {"
                ..........
                .|.F..|...
                ..|....-..
                ...L.F-..J
                L...#...-.
                .....-...|
                ..7#L..|..
                |.........
                ..||..-.-.
                ..........
            "}),
            2663193
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 8745620588);
    }
}
