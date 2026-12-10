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

pub fn part2(input: &str) -> u64 {
    0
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
        assert_eq!(part2(EXAMPLE_INPUT), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 0);
    }
}
