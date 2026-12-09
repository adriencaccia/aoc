const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const SIDES: u8 = UP | RIGHT | DOWN | LEFT;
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

    /// Fills every damaged trace whose shape is forced
    fn deduce(&mut self) {
        // Damaged neighbors of the traces just filled, which may now be forced too
        let mut stack: Vec<u16> = Vec::new();
        for start in 0..self.grid.len() {
            if self.grid[start] != DAMAGED {
                continue;
            }
            stack.push(start as u16);
            while let Some(index) = stack.pop() {
                let index = index as usize;
                if self.grid[index] != DAMAGED {
                    continue;
                }
                let (must, can) = self.constraints(index);
                let deduced = if must.count_ones() == 2 {
                    must
                } else if can.count_ones() == 2 {
                    can
                } else {
                    continue;
                };
                self.grid[index] = deduced;
                for (_, _, neighbor) in self.neighbors(index) {
                    if self.grid[neighbor] == DAMAGED {
                        stack.push(neighbor as u16);
                    }
                }
            }
        }
    }

    /// The sides a trace at `index` must connect, because a neighboring trace points into it,
    /// and the sides it can connect: those, plus the ones facing damaged traces
    fn constraints(&self, index: usize) -> (u8, u8) {
        let (mut must, mut can) = (0, 0);
        for (side, opposite, neighbor) in self.neighbors(index) {
            let tile = self.grid[neighbor];
            if tile & opposite != 0 {
                must |= side;
                can |= side;
            } else if tile == DAMAGED {
                can |= side;
            }
        }
        (must, can)
    }

    /// The damaged traces that the trace at `index` points into
    fn damaged_pointed_by(&self, index: usize) -> [Option<usize>; 2] {
        let sides = self.grid[index];
        let mut pointed = self
            .neighbors(index)
            .into_iter()
            .filter(|&(side, _, neighbor)| sides & side != 0 && self.grid[neighbor] == DAMAGED)
            .map(|(_, _, neighbor)| neighbor);
        [pointed.next(), pointed.next()]
    }

    /// Fills the damaged neighbors of `index` that are now forced, and theirs in turn, logging
    /// each filled index; false on a tile left without a shape or on a loop leaving traces out
    fn propagate(&mut self, paths: &mut Paths, index: usize, filled: &mut Vec<u16>) -> bool {
        // The traces filled by this call whose neighbors are still to check
        let mut next = filled.len();
        let mut index = index;
        loop {
            for (_, _, neighbor) in self.neighbors(index) {
                if self.grid[neighbor] != DAMAGED {
                    continue;
                }
                let (must, can) = self.constraints(neighbor);
                if must.count_ones() > 2 || can.count_ones() < 2 {
                    return false;
                }
                let deduced = if must.count_ones() == 2 {
                    must
                } else if can.count_ones() == 2 {
                    can
                } else {
                    continue;
                };
                self.grid[neighbor] = deduced;
                filled.push(neighbor as u16);
                if !paths.place(self, neighbor) {
                    return false;
                }
            }
            let Some(&forced) = filled.get(next) else {
                return true;
            };
            index = forced as usize;
            next += 1;
        }
    }

    /// Tries every fitting shape for `damaged[0]`, then the rest, undoing on dead ends and on
    /// loops that leave traces out
    fn backtrack(&mut self, paths: &mut Paths, damaged: &[usize], filled: &mut Vec<u16>) -> bool {
        let Some((&index, rest)) = damaged.split_first() else {
            return true;
        };
        // Already forced by an earlier placement
        if self.grid[index] != DAMAGED {
            return self.backtrack(paths, rest, filled);
        }
        let (must, can) = self.constraints(index);
        for sides in SHAPES {
            if sides & must == must && sides & !can == 0 {
                self.grid[index] = sides;
                let (mark, filled_mark) = (paths.undo_log.len(), filled.len());
                if paths.place(self, index)
                    && self.propagate(paths, index, filled)
                    && self.backtrack(paths, rest, filled)
                {
                    return true;
                }
                paths.undo(mark);
                for forced in filled.drain(filled_mark..) {
                    self.grid[forced as usize] = DAMAGED;
                }
            }
        }
        self.grid[index] = DAMAGED;
        false
    }

    fn print_time(&self) -> u64 {
        // Row and column count from 1 inside the border, so `row` is already 1 plus the row index
        self.grid
            .chunks(self.stride)
            .enumerate()
            .flat_map(|(row, line)| {
                line.iter().enumerate().skip(1).map(move |(col, &tile)| {
                    BASE_PRINT_TIME[(tile & SIDES) as usize] * (row + 1000 * (col - 1)) as u64
                })
            })
            .sum()
    }
}

// A tile ending an open path: the tile at its other end, and the path's tile count. u16 is enough
// for the input's 142 by 142 bordered grid and keeps the entries small
#[derive(Clone, Copy)]
struct End {
    other: u16,
    length: u16,
}

/// The open paths of traces, by their ends: placing a trace extends, joins or closes them
struct Paths {
    ends: Vec<End>,
    // Entries to restore when backtracking: index and previous value
    undo_log: Vec<(u16, End)>,
    // Tiles the single loop has to go through
    trace_count: u16,
}

impl Paths {
    fn new(board: &Board) -> Self {
        let mut paths = Self {
            ends: vec![
                End {
                    other: u16::MAX,
                    length: 0,
                };
                board.grid.len()
            ],
            undo_log: Vec::new(),
            trace_count: board
                .grid
                .iter()
                .filter(|&&tile| tile & (SIDES | DAMAGED) != 0)
                .count() as u16,
        };
        for start in 0..board.grid.len() {
            let sides = board.grid[start];
            if sides & SIDES == 0 || paths.ends[start].other != u16::MAX {
                continue;
            }
            // Only a trace pointing into a damaged tile ends an open path
            let connected = board
                .neighbors(start)
                .into_iter()
                .filter(|&(side, _, _)| sides & side != 0);
            if !connected
                .clone()
                .any(|(_, _, neighbor)| board.grid[neighbor] == DAMAGED)
            {
                continue;
            }
            // Walk to the other end: the last trace reached through the traces it connects to
            let (mut previous, mut current, mut length) = (usize::MAX, start, 1);
            while let Some(next) = board
                .neighbors(current)
                .into_iter()
                .filter(|&(side, _, neighbor)| {
                    board.grid[current] & side != 0 && neighbor != previous
                })
                .map(|(_, _, neighbor)| neighbor)
                .find(|&neighbor| board.grid[neighbor] != DAMAGED)
            {
                (previous, current, length) = (current, next, length + 1);
            }
            paths.ends[start] = End {
                other: current as u16,
                length,
            };
            paths.ends[current] = End {
                other: start as u16,
                length,
            };
        }
        paths
    }

    fn set(&mut self, index: usize, other: usize, length: u16) {
        self.undo_log.push((index as u16, self.ends[index]));
        self.ends[index] = End {
            other: other as u16,
            length,
        };
    }

    /// Records the trace just placed at `index`; false if it closes, or forces a damaged trace to
    /// close, a loop that leaves traces out
    fn place(&mut self, board: &Board, index: usize) -> bool {
        let sides = board.grid[index];
        let mut ends = board
            .neighbors(index)
            .into_iter()
            .filter(|&(side, _, neighbor)| sides & side != 0 && board.grid[neighbor] != DAMAGED)
            .map(|(_, _, neighbor)| neighbor);
        let (first_end, second_end, length) = match (ends.next(), ends.next()) {
            (None, _) => {
                self.set(index, index, 1);
                return true;
            }
            (Some(end), None) => {
                let far = self.ends[end].other as usize;
                let length = self.ends[end].length + 1;
                self.set(index, far, length);
                self.set(far, index, length);
                (index, far, length)
            }
            (Some(first), Some(second)) => {
                let (far_first, far_second) = (
                    self.ends[first].other as usize,
                    self.ends[second].other as usize,
                );
                if far_first == second {
                    return self.ends[first].length + 1 == self.trace_count;
                }
                let length = self.ends[first].length + self.ends[second].length + 1;
                self.set(far_first, far_second, length);
                self.set(far_second, far_first, length);
                (far_first, far_second, length)
            }
        };
        // Both ends pointing into the same damaged trace force it to close the loop; that needs
        // the ends two steps apart
        length + 1 == self.trace_count
            || !matches!(first_end.abs_diff(second_end), distance if distance == 2
                || distance == 2 * board.stride
                || distance == board.stride - 1
                || distance == board.stride + 1)
            || !board
                .damaged_pointed_by(first_end)
                .into_iter()
                .flatten()
                .any(|damaged| {
                    board
                        .damaged_pointed_by(second_end)
                        .contains(&Some(damaged))
                })
    }

    fn undo(&mut self, mark: usize) {
        for (index, end) in self.undo_log.drain(mark..).rev() {
            self.ends[index as usize] = end;
        }
    }
}

pub fn part1(input: &str) -> u64 {
    let mut board = Board::parse(input);
    board.deduce();
    board.print_time()
}

pub fn part2(input: &str) -> u64 {
    let mut board = Board::parse(input);
    board.deduce();
    let damaged: Vec<usize> = (0..board.grid.len())
        .filter(|&index| board.grid[index] == DAMAGED)
        .collect();
    let mut paths = Paths::new(&board);
    assert!(
        board.backtrack(&mut paths, &damaged, &mut Vec::new()),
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
