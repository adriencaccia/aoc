// The input grid is 141 by 141
const SIZE: usize = 141;

struct Forest<'a> {
    bytes: &'a [u8],
    stride: usize,
    rows: usize,
    cols: usize,
    trees: Vec<(usize, usize)>,
    // Index in `trees` of the first tree of each row, plus the tree count
    row_starts: Vec<usize>,
}

impl Forest<'_> {
    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.bytes[row * self.stride + col] == b'#'
    }
}

fn parse(input: &str) -> Forest<'_> {
    let bytes = input.as_bytes();
    let stride = bytes.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    let cols = stride - 1;
    let rows = bytes.len().div_ceil(stride);
    let mut trees = Vec::with_capacity(1500);
    let mut row_starts = Vec::with_capacity(rows + 1);
    for (row, line) in bytes.chunks(stride).enumerate() {
        row_starts.push(trees.len());
        for (col, &byte) in line[..cols].iter().enumerate() {
            if byte == b'#' {
                trees.push((row, col));
            }
        }
    }
    row_starts.push(trees.len());
    Forest {
        bytes,
        stride,
        rows,
        cols,
        trees,
        row_starts,
    }
}

pub fn part1(input: &str) -> u32 {
    let forest = parse(input);
    let (rows, trees) = (forest.rows, &forest.trees);
    let mut squares = 0;
    let mut row_start = 0;
    for (index, &(row, col)) in trees.iter().enumerate() {
        if trees[row_start].0 != row {
            row_start = index;
        }
        for &(_, left) in &trees[row_start..index] {
            let side = col - left;
            if row + side < rows
                && forest.is_tree(row + side, left)
                && forest.is_tree(row + side, col)
            {
                squares += 1;
            }
        }
    }
    squares
}

pub fn part2(input: &str) -> u32 {
    let forest = parse(input);
    let (rows, cols, trees, row_starts) =
        (forest.rows, forest.cols, &forest.trees, &forest.row_starts);
    let mut grid = [[false; SIZE]; SIZE];
    for &(row, col) in trees {
        grid[row][col] = true;
    }

    let mut squares = 0;
    for &(top_right_row, top_right_col) in trees {
        let last_row = (top_right_row + cols - 1 - top_right_col).min(rows - 1);
        for top_left_row in top_right_row..=last_row {
            let row_diff = top_left_row - top_right_row;
            let row_trees = &trees[row_starts[top_left_row]..row_starts[top_left_row + 1]];
            let min_col = top_right_col.saturating_sub(rows - 1 - top_left_row);
            let first = row_trees.partition_point(|&(_, col)| col < min_col);
            for &(_, top_left_col) in &row_trees[first..] {
                if top_left_col >= top_right_col {
                    break;
                }
                let col_diff = top_right_col - top_left_col;
                if grid[top_left_row + col_diff][top_left_col + row_diff]
                    && grid[top_right_row + col_diff][top_right_col + row_diff]
                {
                    squares += 1;
                }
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
