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

/// A region's open tiles, numbered compartment by compartment: each compartment is a maze walled
/// in around one shelter and one robot
struct Compartments {
    // Tile number of each region byte, `u16::MAX` until numbered
    numbers: [u16; MAX_REGION_BYTES],
    // Region byte of each tile
    bytes: Vec<u16>,
    // Fewest moves from each tile to its compartment's shelter
    distances: Vec<u16>,
    // Next tile towards the shelter, and the instruction that reaches it
    parents: Vec<u16>,
    directions: Vec<u8>,
    // Tile reached from each tile by moving up, down, left and right
    moves: Vec<[u16; 4]>,
    // First tile of each compartment, then the tile count
    firsts: Vec<u16>,
    // Starting tile of each compartment's robot
    robots: Vec<u16>,
    stack: Vec<(u16, u16, u8)>,
}

impl Compartments {
    fn new() -> Self {
        Compartments {
            numbers: [u16::MAX; MAX_REGION_BYTES],
            bytes: Vec::with_capacity(MAX_REGION_BYTES),
            distances: Vec::with_capacity(MAX_REGION_BYTES),
            parents: Vec::with_capacity(MAX_REGION_BYTES),
            directions: Vec::with_capacity(MAX_REGION_BYTES),
            moves: Vec::with_capacity(MAX_REGION_BYTES),
            firsts: Vec::with_capacity(MAX_ROBOTS + 1),
            robots: Vec::with_capacity(MAX_ROBOTS),
            stack: Vec::with_capacity(MAX_REGION_BYTES),
        }
    }

    /// Numbers the tiles of each compartment depth first from its shelter, so that a tile's first
    /// child follows it
    fn number(&mut self, region: &[u8]) {
        let stride = region.iter().position(|&byte| byte == b'\n').unwrap() + 1;
        self.numbers[..region.len()].fill(u16::MAX);
        self.bytes.clear();
        self.distances.clear();
        self.parents.clear();
        self.directions.clear();
        self.firsts.clear();
        self.robots.clear();
        for shelter in (0..region.len()).filter(|&byte| region[byte] == b'S') {
            let first = self.bytes.len() as u16;
            self.firsts.push(first);
            self.numbers[shelter] = first;
            // Bytes still to number, with their parent tile and the instruction towards it
            self.stack.push((shelter as u16, first, u8::MAX));
            while let Some((byte, parent, direction)) = self.stack.pop() {
                let tile = self.bytes.len() as u16;
                let byte = byte as usize;
                self.numbers[byte] = tile;
                self.bytes.push(byte as u16);
                self.distances.push(if tile == first {
                    0
                } else {
                    self.distances[parent as usize] + 1
                });
                self.parents
                    .push(if tile == first { first } else { parent });
                self.directions.push(direction);
                if region[byte] == b'@' {
                    self.robots.push(tile);
                }
                for (direction, neighbor) in [byte - stride, byte + stride, byte - 1, byte + 1]
                    .into_iter()
                    .enumerate()
                {
                    if region[neighbor] != b'#' && self.numbers[neighbor] == u16::MAX {
                        // Marks it as reached until it is numbered
                        self.numbers[neighbor] = 0;
                        // Up and down, left and right, are 0 and 1, 2 and 3
                        self.stack
                            .push((neighbor as u16, tile, direction as u8 ^ 1));
                    }
                }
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

impl Compartments {
    /// Longest common subsequence of the instructions along the paths from tiles `a` and `b` to
    /// their shelters, memoized
    #[inline(always)]
    fn common_length(&self, common: &mut CommonLengths, pair: &Pair, a: u16, b: u16) -> u16 {
        let (a_depth, b_depth) = (common.depths[a as usize], common.depths[b as usize]);
        if a_depth != u16::MAX && b_depth != u16::MAX {
            return common.start_paths[pair.start_paths_offset
                + a_depth as usize * pair.start_paths_columns
                + b_depth as usize];
        }
        match common.others.get(&(pair.index(a, b) as u32)) {
            Some(&known) => known,
            None => self.compute_common_length(common, pair, a, b),
        }
    }

    fn compute_common_length(
        &self,
        common: &mut CommonLengths,
        pair: &Pair,
        a: u16,
        b: u16,
    ) -> u16 {
        let (a_parent, b_parent) = (self.parents[a as usize], self.parents[b as usize]);
        let length = if a == a_parent || b == b_parent {
            0
        } else if self.directions[a as usize] == self.directions[b as usize] {
            self.common_length(common, pair, a_parent, b_parent) + 1
        } else {
            self.common_length(common, pair, a_parent, b)
                .max(self.common_length(common, pair, a, b_parent))
        };
        common.others.insert(pair.index(a, b) as u32, length);
        length
    }

    /// Fewest instructions to bring two robots from any tiles to their shelters, plus one, found
    /// breadth first backwards from the shelters
    fn fill_fewest_instructions(&self, table: &mut [u8], pair: &Pair, queue: &mut Vec<[u16; 2]>) {
        let [a_shelter, b_shelter] = pair.firsts;
        table[pair.index(a_shelter, b_shelter)] = 1;
        queue.clear();
        queue.push(pair.firsts);
        let mut head = 0;
        while let Some(&[a, b]) = queue.get(head) {
            head += 1;
            let length = table[pair.index(a, b)] + 1;
            let (a_moves, b_moves) = (self.moves[a as usize], self.moves[b as usize]);
            for instruction in 0..4 {
                // A tile is reached by the instruction from itself if blocked, and from the
                // neighbor in the opposite direction
                let froms = |tile: u16, moves: [u16; 4]| {
                    [
                        (moves[instruction] == tile).then_some(tile),
                        Some(moves[instruction ^ 1]).filter(|&from| from != tile),
                    ]
                    .into_iter()
                    .flatten()
                };
                for a_from in froms(a, a_moves) {
                    for b_from in froms(b, b_moves) {
                        let index = pair.index(a_from, b_from);
                        if table[index] == 0 {
                            table[index] = length;
                            queue.push([a_from, b_from]);
                        }
                    }
                }
            }
        }
    }
}

/// Where a robot's tile, counted from its compartment's first tile, sits in a packed state
#[derive(Clone, Copy, Default)]
struct Slot {
    first: u16,
    shift: u32,
    mask: u64,
}

// The most pairs of tiles whose fewest instructions are all computed up front
const MAX_EXACT_PAIR_TILES: usize = 1 << 9;

/// Two robots, where their tables start, and whether their table holds fewest instructions plus
/// one
#[derive(Clone, Copy, Default)]
struct Pair {
    robots: [usize; 2],
    firsts: [u16; 2],
    offset: usize,
    columns: usize,
    exact: bool,
    start_paths_offset: usize,
    start_paths_columns: usize,
}

impl Pair {
    fn index(&self, a: u16, b: u16) -> usize {
        self.offset + (a - self.firsts[0]) as usize * self.columns + (b - self.firsts[1]) as usize
    }
}

/// Common path lengths: all computed up front for tiles on the robots' paths from their starting
/// tiles, else memoized
struct CommonLengths {
    // Depth of each tile on its robot's path from its starting tile, else `u16::MAX`
    depths: Vec<u16>,
    // Tiles of each robot's path from its starting tile, from its shelter
    paths: Vec<u16>,
    path_starts: [usize; MAX_ROBOTS + 1],
    start_paths: Vec<u16>,
    // By index in the pair's tables, past the tables of the pairs before it
    others: FxHashMap<u32, u16>,
}

/// A* buffers, reused across regions
struct Broadcast {
    compartments: Compartments,
    queue: Vec<[u16; 2]>,
    common: CommonLengths,
    fewest_moves: FxHashMap<u64, u16>,
    // States to expand, with their fewest moves so far, by those moves plus the heuristic
    buckets: Vec<Vec<(u16, u64)>>,
}

impl Broadcast {
    /// The instructions are at least as many as any two robots alone need: exactly computed for
    /// small compartments, else the shortest common supersequence of their paths to shelter, since
    /// each compartment is a maze so a robot's path must appear in order in the instructions
    fn fewest_instructions(&mut self, region: &[u8]) -> u64 {
        let compartments = &mut self.compartments;
        compartments.number(region);
        let robot_count = compartments.robots.len();
        let firsts = &compartments.firsts;
        let mut slots = [Slot::default(); MAX_ROBOTS];
        let mut start = 0;
        let mut shift = 0;
        for (robot, slot) in slots[..robot_count].iter_mut().enumerate() {
            let first = firsts[robot];
            let last = firsts[robot + 1] - first - 1;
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

        let common = &mut self.common;
        common.depths.clear();
        common.depths.resize(compartments.bytes.len(), u16::MAX);
        common.paths.clear();
        for (robot, &start) in compartments.robots.iter().enumerate() {
            common.path_starts[robot] = common.paths.len();
            let mut tile = start;
            loop {
                common.depths[tile as usize] = compartments.distances[tile as usize];
                common.paths.push(tile);
                if compartments.distances[tile as usize] == 0 {
                    break;
                }
                tile = compartments.parents[tile as usize];
            }
            common.paths[common.path_starts[robot]..].reverse();
        }
        common.path_starts[robot_count] = common.paths.len();
        common.start_paths.clear();

        let mut table_count = 0;
        let mut key_count = 0;
        let mut pairs = [Pair::default(); MAX_ROBOTS * (MAX_ROBOTS - 1) / 2];
        let mut pair_count = 0;
        for first_robot in 0..robot_count {
            for second_robot in first_robot + 1..robot_count {
                let (a_first, b_first) = (firsts[first_robot], firsts[second_robot]);
                let rows = (firsts[first_robot + 1] - a_first) as usize;
                let columns = (firsts[second_robot + 1] - b_first) as usize;
                let exact = rows * columns <= MAX_EXACT_PAIR_TILES;
                let start_paths_offset = common.start_paths.len();
                let a_path = &common.paths
                    [common.path_starts[first_robot]..common.path_starts[first_robot + 1]];
                let b_path = &common.paths
                    [common.path_starts[second_robot]..common.path_starts[second_robot + 1]];
                if !exact {
                    let directions = &compartments.directions;
                    let lengths = &mut common.start_paths;
                    lengths.extend(std::iter::repeat_n(0, b_path.len()));
                    for &a in &a_path[1..] {
                        let previous_row = lengths.len() - b_path.len();
                        lengths.push(0);
                        for (b_depth, &b) in b_path.iter().enumerate().skip(1) {
                            let length = if directions[a as usize] == directions[b as usize] {
                                lengths[previous_row + b_depth - 1] + 1
                            } else {
                                lengths[previous_row + b_depth].max(lengths[lengths.len() - 1])
                            };
                            lengths.push(length);
                        }
                    }
                }
                pairs[pair_count] = Pair {
                    robots: [first_robot, second_robot],
                    firsts: [a_first, b_first],
                    offset: if exact { table_count } else { key_count },
                    columns,
                    exact,
                    start_paths_offset,
                    start_paths_columns: b_path.len(),
                };
                *if exact {
                    &mut table_count
                } else {
                    &mut key_count
                } += rows * columns;
                pair_count += 1;
            }
        }
        let pairs = &mut pairs[..pair_count];
        pairs.sort_unstable_by_key(|pair| !pair.exact);
        let (exact_pairs, other_pairs) = pairs.split_at(pairs.partition_point(|pair| pair.exact));
        let compartments = &self.compartments;
        let tables = &mut vec![0; table_count];
        common.others.clear();
        for pair in exact_pairs {
            compartments.fill_fewest_instructions(tables, pair, &mut self.queue);
        }
        let tables = &*tables;
        // Exact two-robot counts for each instruction's next tiles, one table at a time
        let exact_heuristics = |tiles: &[[u16; MAX_ROBOTS]; 4]| {
            let mut estimates = [0; 4];
            for pair in exact_pairs {
                for (estimate, tiles) in estimates.iter_mut().zip(tiles) {
                    let (a, b) = (tiles[pair.robots[0]], tiles[pair.robots[1]]);
                    *estimate = (*estimate).max(tables[pair.index(a, b)] as u16 - 1);
                }
            }
            estimates
        };
        let mut other_heuristic = |tiles: &[u16; MAX_ROBOTS]| {
            other_pairs
                .iter()
                .map(|pair| {
                    let (a, b) = (tiles[pair.robots[0]], tiles[pair.robots[1]]);
                    compartments.distances[a as usize] + compartments.distances[b as usize]
                        - compartments.common_length(common, pair, a, b)
                })
                .max()
                .unwrap_or(0)
        };

        let moves = &compartments.moves;
        self.fewest_moves.clear();
        self.fewest_moves.insert(start, 0);
        self.buckets.iter_mut().for_each(Vec::clear);
        let mut start_tiles = [0; MAX_ROBOTS];
        start_tiles[..robot_count].copy_from_slice(&compartments.robots);
        let mut estimate =
            exact_heuristics(&[start_tiles; 4])[0].max(other_heuristic(&start_tiles)) as usize;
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
                let mut tiles = [[0; MAX_ROBOTS]; 4];
                for (robot, slot) in slots.iter().enumerate() {
                    let tile = slot.first as usize + ((robots >> slot.shift) & slot.mask) as usize;
                    for (instruction, &to) in moves[tile].iter().enumerate() {
                        nexts[instruction] |= ((to - slot.first) as u64) << slot.shift;
                        tiles[instruction][robot] = to;
                    }
                }
                let exact_estimates = if exact_pairs.is_empty() {
                    [0; 4]
                } else {
                    exact_heuristics(&tiles)
                };
                for ((next, tiles), exact_estimate) in
                    nexts.into_iter().zip(&tiles).zip(exact_estimates)
                {
                    if next == robots {
                        continue;
                    }
                    let fewest = self.fewest_moves.entry(next).or_insert(u16::MAX);
                    if moves_so_far + 1 < *fewest {
                        *fewest = moves_so_far + 1;
                        let next_estimate =
                            (moves_so_far + 1 + exact_estimate.max(other_heuristic(tiles)))
                                as usize;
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
        queue: Vec::with_capacity(MAX_EXACT_PAIR_TILES),
        common: CommonLengths {
            depths: Vec::with_capacity(MAX_REGION_BYTES),
            paths: Vec::with_capacity(MAX_REGION_BYTES),
            path_starts: [0; MAX_ROBOTS + 1],
            start_paths: Vec::new(),
            others: FxHashMap::default(),
        },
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
