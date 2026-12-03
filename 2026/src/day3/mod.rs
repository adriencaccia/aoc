// The input grid is 141 by 141
const SIZE: usize = 141;

pub fn part1(input: &str) -> u32 {
    let mut grid = [[false; SIZE]; SIZE];
    let mut rows = 0;
    let mut cols = 0;
    for (row, line) in input.lines().enumerate() {
        for (col, byte) in line.bytes().enumerate() {
            grid[row][col] = byte == b'#';
        }
        rows = row + 1;
        cols = line.len();
    }

    let mut squares = 0;
    let mut row_trees: Vec<usize> = Vec::with_capacity(cols);
    for row in 0..rows {
        row_trees.clear();
        for col in 0..cols {
            if !grid[row][col] {
                continue;
            }
            for &left in &row_trees {
                let side = col - left;
                if row + side < rows && grid[row + side][left] && grid[row + side][col] {
                    squares += 1;
                }
            }
            row_trees.push(col);
        }
    }
    squares
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 5);
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 325);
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
