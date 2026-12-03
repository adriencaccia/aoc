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
    let mut grid = [[false; SIZE]; SIZE];
    let mut trees: Vec<(usize, usize)> = Vec::with_capacity(1500);
    let mut rows = 0;
    let mut cols = 0;
    for (row, line) in input.lines().enumerate() {
        for (col, byte) in line.bytes().enumerate() {
            if byte == b'#' {
                grid[row][col] = true;
                trees.push((row, col));
            }
        }
        rows = row + 1;
        cols = line.len();
    }

    let mut squares = 0;
    for &(top_right_row, top_right_col) in &trees {
        for &(top_left_row, top_left_col) in &trees {
            if top_left_row < top_right_row || top_left_col >= top_right_col {
                continue;
            }
            let row_diff = top_left_row - top_right_row;
            let col_diff = top_right_col - top_left_col;
            if top_right_col + row_diff >= cols || top_left_row + col_diff >= rows {
                continue;
            }
            let (bottom_left_row, bottom_left_col) =
                (top_left_row + col_diff, top_left_col + row_diff);
            let (bottom_right_row, bottom_right_col) =
                (top_right_row + col_diff, top_right_col + row_diff);
            if grid[bottom_left_row][bottom_left_col] && grid[bottom_right_row][bottom_right_col] {
                squares += 1;
            }
        }
    }
    squares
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
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 1252);
    }
}
