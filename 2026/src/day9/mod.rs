const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

/// The sides a tile connects to
fn connections(tile: u8) -> u8 {
    match tile {
        b'|' => UP | DOWN,
        b'-' => LEFT | RIGHT,
        b'F' => DOWN | RIGHT,
        b'7' => DOWN | LEFT,
        b'L' => UP | RIGHT,
        b'J' => UP | LEFT,
        _ => 0,
    }
}

fn shape(sides: u8) -> u8 {
    match sides {
        s if s == UP | DOWN => b'|',
        s if s == LEFT | RIGHT => b'-',
        s if s == DOWN | RIGHT => b'F',
        s if s == DOWN | LEFT => b'7',
        s if s == UP | RIGHT => b'L',
        s if s == UP | LEFT => b'J',
        _ => unreachable!(),
    }
}

fn base_print_time(tile: u8) -> u64 {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

struct Board {
    grid: Vec<u8>,
    width: usize,
    height: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let bytes = input.as_bytes();
        let width = bytes.iter().position(|&byte| byte == b'\n').unwrap();
        let grid: Vec<u8> = bytes
            .iter()
            .copied()
            .filter(|&byte| byte != b'\n')
            .collect();
        let height = grid.len() / width;
        Self {
            grid,
            width,
            height,
        }
    }

    /// For each side of `index`: the side, the neighbor's side facing back, and the neighbor
    fn neighbors(&self, index: usize) -> [(u8, u8, Option<usize>); 4] {
        let (row, col) = (index / self.width, index % self.width);
        [
            (UP, DOWN, (row > 0).then(|| index - self.width)),
            (
                DOWN,
                UP,
                (row + 1 < self.height).then(|| index + self.width),
            ),
            (LEFT, RIGHT, (col > 0).then(|| index - 1)),
            (RIGHT, LEFT, (col + 1 < self.width).then(|| index + 1)),
        ]
    }

    /// Fills every damaged trace whose shape is forced, returning the ones left
    fn deduce(&mut self) -> Vec<usize> {
        let mut damaged: Vec<usize> = (0..self.grid.len())
            .filter(|&index| self.grid[index] == b'.')
            .collect();
        loop {
            let mut filled = false;
            damaged.retain(|&index| {
                // Sides that can connect, and the ones a neighboring trace already points into
                let mut sides = 0;
                let mut pointed = 0;
                for (side, opposite, neighbor) in self.neighbors(index) {
                    let Some(neighbor) = neighbor else {
                        continue;
                    };
                    let tile = self.grid[neighbor];
                    if connections(tile) & opposite != 0 {
                        pointed |= side;
                        sides |= side;
                    } else if tile == b'.' {
                        sides |= side;
                    }
                }
                let deduced = if pointed.count_ones() == 2 {
                    pointed
                } else if sides.count_ones() == 2 {
                    sides
                } else {
                    return true;
                };
                self.grid[index] = shape(deduced);
                filled = true;
                false
            });
            if !filled {
                return damaged;
            }
        }
    }

    /// Whether `tile` at `index` agrees with every neighbor already known
    fn fits(&self, index: usize, tile: u8) -> bool {
        let sides = connections(tile);
        self.neighbors(index)
            .into_iter()
            .all(|(side, opposite, neighbor)| match neighbor {
                None => sides & side == 0,
                Some(neighbor) => match self.grid[neighbor] {
                    b'.' => true,
                    neighbor_tile => {
                        (sides & side != 0) == (connections(neighbor_tile) & opposite != 0)
                    }
                },
            })
    }

    /// The neighbor of `index` on `side`
    fn step(&self, index: usize, side: u8) -> usize {
        match side {
            UP => index - self.width,
            DOWN => index + self.width,
            LEFT => index - 1,
            _ => index + 1,
        }
    }

    /// Whether the tile at `index` closed a loop that leaves out some of the `trace_count` traces
    fn closes_short_loop(&self, index: usize, trace_count: usize) -> bool {
        let sides = connections(self.grid[index]);
        let ends = [UP, DOWN, LEFT, RIGHT]
            .into_iter()
            .filter(|&side| sides & side != 0)
            .map(|side| self.step(index, side));
        // Only a tile joining two traces can close a loop
        if ends.clone().any(|end| self.grid[end] == b'.') {
            return false;
        }
        let (mut previous, mut current) = (index, ends.min().unwrap());
        let mut length = 1;
        while current != index {
            if self.grid[current] == b'.' {
                return false;
            }
            let current_sides = connections(self.grid[current]);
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
        for tile in [b'|', b'-', b'F', b'7', b'L', b'J'] {
            if self.fits(index, tile) {
                self.grid[index] = tile;
                if !self.closes_short_loop(index, trace_count) && self.backtrack(rest, trace_count)
                {
                    return true;
                }
            }
        }
        self.grid[index] = b'.';
        false
    }

    fn print_time(&self) -> u64 {
        (0..self.grid.len())
            .map(|index| {
                let (row, col) = (index / self.width, index % self.width);
                base_print_time(self.grid[index]) * (1 + row as u64 + 1000 * col as u64)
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
    let trace_count = board.grid.iter().filter(|&&tile| tile != b'#').count();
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
