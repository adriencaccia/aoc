use rustc_hash::FxHashMap;

// The largest region is 49 rows of 97 tiles, plus their newlines
const MAX_REGION_BYTES: usize = 49 * 98;

/// Breadth-first search buffers, reused across robots
struct Search {
    // Number of the last search that reached each tile
    seen: [u8; MAX_REGION_BYTES],
    search: u8,
    frontier: Vec<u16>,
    next: Vec<u16>,
}

impl Search {
    /// Fewest moves from `start` to the nearest shelter; every region is walled with crystals
    fn moves_to_nearest_shelter(&mut self, region: &[u8], stride: usize, start: usize) -> u64 {
        self.search += 1;
        self.seen[start] = self.search;
        self.frontier.clear();
        self.frontier.push(start as u16);
        self.next.clear();
        let mut moves = 0;
        loop {
            for &index in &self.frontier {
                let index = index as usize;
                if region[index] == b'S' {
                    return moves;
                }
                for neighbor in [index - stride, index + stride, index - 1, index + 1] {
                    if region[neighbor] != b'#' && self.seen[neighbor] != self.search {
                        self.seen[neighbor] = self.search;
                        self.next.push(neighbor as u16);
                    }
                }
            }
            std::mem::swap(&mut self.frontier, &mut self.next);
            self.next.clear();
            moves += 1;
        }
    }
}

pub fn part1(input: &str) -> u64 {
    let mut search = Search {
        seen: [0; MAX_REGION_BYTES],
        search: 0,
        frontier: Vec::with_capacity(256),
        next: Vec::with_capacity(256),
    };
    input
        .trim_end()
        .split("\n\n")
        .map(|region| {
            let region = region.as_bytes();
            let stride = region.iter().position(|&byte| byte == b'\n').unwrap() + 1;
            (0..region.len())
                .filter(|&index| region[index] == b'@')
                .map(|robot| search.moves_to_nearest_shelter(region, stride, robot))
                .sum::<u64>()
        })
        .product()
}

// The most robots in a region
const MAX_ROBOTS: usize = 12;

/// A region's open tiles, numbered compartment by compartment: each compartment is walled in
/// around one shelter and one robot
struct Compartments {
    // Tile number of each region byte, `u16::MAX` until numbered
    numbers: [u16; MAX_REGION_BYTES],
    // Region byte of each tile
    bytes: Vec<u16>,
    // Fewest moves from each tile to its compartment's shelter
    distances: Vec<u16>,
    // Tile reached from each tile by moving up, down, left and right
    moves: Vec<[u16; 4]>,
    // First tile of each compartment, then the tile count
    firsts: Vec<u16>,
    // Starting tile of each compartment's robot
    robots: Vec<u16>,
}

impl Compartments {
    fn new() -> Self {
        Compartments {
            numbers: [u16::MAX; MAX_REGION_BYTES],
            bytes: Vec::with_capacity(MAX_REGION_BYTES),
            distances: Vec::with_capacity(MAX_REGION_BYTES),
            moves: Vec::with_capacity(MAX_REGION_BYTES),
            firsts: Vec::with_capacity(MAX_ROBOTS + 1),
            robots: Vec::with_capacity(MAX_ROBOTS),
        }
    }

    /// Numbers the tiles of each compartment breadth first from its shelter
    fn number(&mut self, region: &[u8]) {
        let stride = region.iter().position(|&byte| byte == b'\n').unwrap() + 1;
        self.numbers[..region.len()].fill(u16::MAX);
        self.bytes.clear();
        self.distances.clear();
        self.firsts.clear();
        self.robots.clear();
        for shelter in (0..region.len()).filter(|&byte| region[byte] == b'S') {
            let first = self.bytes.len();
            self.firsts.push(first as u16);
            self.numbers[shelter] = first as u16;
            self.bytes.push(shelter as u16);
            self.distances.push(0);
            let mut tile = first;
            while let Some(&byte) = self.bytes.get(tile) {
                let byte = byte as usize;
                if region[byte] == b'@' {
                    self.robots.push(tile as u16);
                }
                for neighbor in [byte - stride, byte + stride, byte - 1, byte + 1] {
                    if region[neighbor] != b'#' && self.numbers[neighbor] == u16::MAX {
                        self.numbers[neighbor] = self.bytes.len() as u16;
                        self.bytes.push(neighbor as u16);
                        self.distances.push(self.distances[tile] + 1);
                    }
                }
                tile += 1;
            }
        }
        self.firsts.push(self.bytes.len() as u16);
        let numbers = &self.numbers;
        self.moves.clear();
        self.moves.extend(self.bytes.iter().map(|&byte| {
            let byte = byte as usize;
            [byte - stride, byte + stride, byte - 1, byte + 1].map(|neighbor| {
                if region[neighbor] == b'#' {
                    numbers[byte]
                } else {
                    numbers[neighbor]
                }
            })
        }));
    }
}

/// Where a robot's tile, counted from its compartment's first tile, sits in a packed state
#[derive(Clone, Copy, Default)]
struct Slot {
    first: u16,
    shift: u32,
    mask: u64,
}

/// A* buffers, reused across regions
struct Broadcast {
    compartments: Compartments,
    fewest_moves: FxHashMap<u64, u16>,
    // States to expand, with their fewest moves so far, by those moves plus the farthest
    // robot's distance
    buckets: Vec<Vec<(u16, u64)>>,
}

impl Broadcast {
    fn fewest_instructions(&mut self, region: &[u8]) -> u64 {
        let compartments = &mut self.compartments;
        compartments.number(region);
        let robot_count = compartments.robots.len();
        let mut slots = [Slot::default(); MAX_ROBOTS];
        let mut start = 0;
        let mut shift = 0;
        for (robot, slot) in slots[..robot_count].iter_mut().enumerate() {
            let first = compartments.firsts[robot];
            let last = compartments.firsts[robot + 1] - first - 1;
            let bits = u16::BITS - last.leading_zeros();
            *slot = Slot {
                first,
                shift,
                mask: (1 << bits) - 1,
            };
            start |= ((compartments.robots[robot] - first) as u64) << shift;
            shift += bits;
        }
        let slots = &slots[..robot_count];
        let distances = &compartments.distances;
        let moves = &compartments.moves;

        self.fewest_moves.clear();
        self.fewest_moves.insert(start, 0);
        self.buckets.iter_mut().for_each(Vec::clear);
        let mut estimate = compartments.robots[..robot_count]
            .iter()
            .map(|&tile| distances[tile as usize])
            .max()
            .unwrap() as usize;
        if self.buckets.len() <= estimate {
            self.buckets.resize_with(estimate + 1, Vec::new);
        }
        self.buckets[estimate].push((0, start));
        loop {
            while let Some((moves_so_far, robots)) = self.buckets[estimate].pop() {
                if self.fewest_moves[&robots] < moves_so_far {
                    continue;
                }
                if moves_so_far as usize == estimate {
                    return moves_so_far as u64;
                }
                let mut nexts = [0; 4];
                let mut farthest = [0; 4];
                for slot in slots {
                    let tile = slot.first as usize + ((robots >> slot.shift) & slot.mask) as usize;
                    for (instruction, &to) in moves[tile].iter().enumerate() {
                        nexts[instruction] |= ((to - slot.first) as u64) << slot.shift;
                        farthest[instruction] = farthest[instruction].max(distances[to as usize]);
                    }
                }
                for (next, farthest) in nexts.into_iter().zip(farthest) {
                    let fewest = self.fewest_moves.entry(next).or_insert(u16::MAX);
                    if moves_so_far + 1 < *fewest {
                        *fewest = moves_so_far + 1;
                        let next_estimate = (moves_so_far + 1 + farthest) as usize;
                        if self.buckets.len() <= next_estimate {
                            self.buckets.resize_with(next_estimate + 1, Vec::new);
                        }
                        self.buckets[next_estimate].push((moves_so_far + 1, next));
                    }
                }
            }
            estimate += 1;
        }
    }
}

pub fn part2(input: &str) -> u64 {
    let mut broadcast = Broadcast {
        compartments: Compartments::new(),
        fewest_moves: FxHashMap::default(),
        buckets: Vec::new(),
    };
    input
        .trim_end()
        .split("\n\n")
        .map(|region| broadcast.fewest_instructions(region.as_bytes()))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 48384);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 32281804800);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 21 * 16 * 34);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 689375232);
    }
}
