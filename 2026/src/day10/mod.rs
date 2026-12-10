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

type Robots = [u16; MAX_ROBOTS];

/// A* buffers, reused across regions
struct Broadcast {
    // Fewest moves from each tile to its nearest shelter
    distances: [u16; MAX_REGION_BYTES],
    queue: Vec<u16>,
    fewest_moves: FxHashMap<Robots, u16>,
    // States to expand, by fewest moves so far plus the farthest robot's distance
    buckets: Vec<Vec<(u16, Robots)>>,
}

impl Broadcast {
    fn fewest_instructions(&mut self, region: &[u8]) -> u64 {
        let stride = region.iter().position(|&byte| byte == b'\n').unwrap() + 1;
        self.distances.fill(u16::MAX);
        self.queue.clear();
        let mut start = [0; MAX_ROBOTS];
        let mut robot_count = 0;
        for (index, &byte) in region.iter().enumerate() {
            match byte {
                b'S' => {
                    self.distances[index] = 0;
                    self.queue.push(index as u16);
                }
                b'@' => {
                    start[robot_count] = index as u16;
                    robot_count += 1;
                }
                _ => {}
            }
        }
        let mut head = 0;
        while let Some(&index) = self.queue.get(head) {
            head += 1;
            let index = index as usize;
            for neighbor in [index - stride, index + stride, index - 1, index + 1] {
                if region[neighbor] != b'#' && self.distances[neighbor] == u16::MAX {
                    self.distances[neighbor] = self.distances[index] + 1;
                    self.queue.push(neighbor as u16);
                }
            }
        }

        let distances = &self.distances;
        let farthest = |robots: &Robots| {
            robots[..robot_count]
                .iter()
                .map(|&robot| distances[robot as usize])
                .max()
                .unwrap()
        };
        self.fewest_moves.clear();
        self.fewest_moves.insert(start, 0);
        self.buckets.iter_mut().for_each(Vec::clear);
        let mut estimate = farthest(&start) as usize;
        if self.buckets.len() <= estimate {
            self.buckets.resize_with(estimate + 1, Vec::new);
        }
        self.buckets[estimate].push((0, start));
        loop {
            while let Some((moves, robots)) = self.buckets[estimate].pop() {
                if self.fewest_moves[&robots] < moves {
                    continue;
                }
                if moves as usize == estimate {
                    return moves as u64;
                }
                for offset in [stride.wrapping_neg(), stride, usize::MAX, 1] {
                    let mut next = robots;
                    for robot in &mut next[..robot_count] {
                        let to = (*robot as usize).wrapping_add(offset);
                        if region[to] != b'#' {
                            *robot = to as u16;
                        }
                    }
                    let fewest = self.fewest_moves.entry(next).or_insert(u16::MAX);
                    if moves + 1 < *fewest {
                        *fewest = moves + 1;
                        let next_estimate = (moves + 1 + farthest(&next)) as usize;
                        if self.buckets.len() <= next_estimate {
                            self.buckets.resize_with(next_estimate + 1, Vec::new);
                        }
                        self.buckets[next_estimate].push((moves + 1, next));
                    }
                }
            }
            estimate += 1;
        }
    }
}

pub fn part2(input: &str) -> u64 {
    let mut broadcast = Broadcast {
        distances: [0; MAX_REGION_BYTES],
        queue: Vec::with_capacity(MAX_REGION_BYTES),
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
