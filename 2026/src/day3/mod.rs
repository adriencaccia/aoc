// The input grid is 141 by 141
const SIZE: usize = 141;

struct Forest<'a> {
    bytes: &'a [u8],
    stride: usize,
    rows: usize,
    // Columns of the trees, row by row, in reading order
    tree_cols: Vec<u8>,
    // Index in `tree_cols` of the first tree of each row, plus the tree count
    row_starts: Vec<usize>,
}

impl Forest<'_> {
    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.bytes[row * self.stride + col] == b'#'
    }

    fn row_tree_cols(&self, row: usize) -> &[u8] {
        &self.tree_cols[self.row_starts[row]..self.row_starts[row + 1]]
    }
}

fn parse(input: &str) -> Forest<'_> {
    let bytes = input.as_bytes();
    let stride = bytes.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    let cols = stride - 1;
    let rows = bytes.len().div_ceil(stride);
    let mut tree_cols = Vec::with_capacity(1500);
    let mut row_starts = Vec::with_capacity(rows + 1);
    for line in bytes.chunks(stride) {
        row_starts.push(tree_cols.len());
        let line = &line[..cols];
        let mut chunks = line.chunks_exact(8);
        for (chunk_index, chunk) in chunks.by_ref().enumerate() {
            // Bit 0 of each byte is set for `#` (0x23) and clear for `.` (0x2E)
            let mut trees = u64::from_le_bytes(chunk.try_into().unwrap()) & 0x0101_0101_0101_0101;
            while trees != 0 {
                tree_cols.push((chunk_index * 8 + trees.trailing_zeros() as usize / 8) as u8);
                trees &= trees - 1;
            }
        }
        let remainder_start = cols - chunks.remainder().len();
        for (offset, &byte) in chunks.remainder().iter().enumerate() {
            if byte == b'#' {
                tree_cols.push((remainder_start + offset) as u8);
            }
        }
    }
    row_starts.push(tree_cols.len());
    Forest {
        bytes,
        stride,
        rows,
        tree_cols,
        row_starts,
    }
}

pub fn part1(input: &str) -> u32 {
    let forest = parse(input);
    let mut squares = 0;
    for row in 0..forest.rows {
        let cols = forest.row_tree_cols(row);
        for (index, &col) in cols.iter().enumerate() {
            for &left in &cols[..index] {
                let side = (col - left) as usize;
                if row + side < forest.rows
                    && forest.is_tree(row + side, left as usize)
                    && forest.is_tree(row + side, col as usize)
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

pub fn part2(input: &str) -> u32 {
    let forest = parse(input);
    let rows = forest.rows;
    let cols = forest.stride - 1;
    let mut grid = [[false; SIZE]; SIZE];
    // `trees_left[row][col]`: index in `tree_cols` of the first tree of `row` at `col` or right of it
    let mut trees_left = [[0u16; SIZE + 1]; SIZE];
    for row in 0..rows {
        let mut index = forest.row_starts[row];
        for col in 0..=cols {
            trees_left[row][col] = index as u16;
            if col < cols && forest.is_tree(row, col) {
                grid[row][col] = true;
                index += 1;
            }
        }
    }

    let mut squares = 0;
    for top_right_row in 0..rows {
        for &top_right_col in forest.row_tree_cols(top_right_row) {
            let top_right_col = top_right_col as usize;
            let last_row = (top_right_row + cols - 1 - top_right_col).min(rows - 1);
            for top_left_row in top_right_row..=last_row {
                let row_diff = top_left_row - top_right_row;
                let min_col = top_right_col.saturating_sub(rows - 1 - top_left_row);
                let first = trees_left[top_left_row][min_col] as usize;
                let end = trees_left[top_left_row][top_right_col] as usize;
                for &top_left_col in &forest.tree_cols[first..end] {
                    let top_left_col = top_left_col as usize;
                    let col_diff = top_right_col - top_left_col;
                    if grid[top_left_row + col_diff][top_left_col + row_diff]
                        && grid[top_right_row + col_diff][top_right_col + row_diff]
                    {
                        squares += 1;
                    }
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
