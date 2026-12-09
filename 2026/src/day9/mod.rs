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

pub fn part1(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let width = bytes.iter().position(|&byte| byte == b'\n').unwrap();
    let mut grid: Vec<u8> = bytes
        .iter()
        .copied()
        .filter(|&byte| byte != b'\n')
        .collect();
    let height = grid.len() / width;
    let mut free: Vec<usize> = (0..grid.len())
        .filter(|&index| grid[index] == b'.')
        .collect();

    loop {
        let mut filled = false;
        free.retain(|&index| {
            let (row, col) = (index / width, index % width);
            // Sides that can connect, and the ones a neighboring trace already points into
            let mut sides = 0;
            let mut pointed = 0;
            for (side, opposite, neighbor) in [
                (UP, DOWN, (row > 0).then(|| index - width)),
                (DOWN, UP, (row + 1 < height).then(|| index + width)),
                (LEFT, RIGHT, (col > 0).then(|| index - 1)),
                (RIGHT, LEFT, (col + 1 < width).then(|| index + 1)),
            ] {
                let Some(neighbor) = neighbor else {
                    continue;
                };
                let tile = grid[neighbor];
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
            grid[index] = shape(deduced);
            filled = true;
            false
        });
        if !filled {
            break;
        }
    }

    (0..grid.len())
        .map(|index| {
            let (row, col) = (index / width, index % width);
            base_print_time(grid[index]) * (1 + row as u64 + 1000 * col as u64)
        })
        .sum()
}

pub fn part2(input: &str) -> u64 {
    0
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
        assert_eq!(part2(EXAMPLE_INPUT), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 0);
    }
}
