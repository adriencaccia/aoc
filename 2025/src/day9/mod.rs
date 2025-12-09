use itertools::Itertools;

type Point = (usize, usize);

fn parse_input(input: &str) -> Vec<Point> {
    input
        .lines()
        .map(|line| {
            let (x, y) = line
                .split(',')
                .map(|num| num.trim().parse().unwrap())
                .collect_tuple()
                .unwrap();
            (x, y)
        })
        .collect()
}

pub fn part1(input: &str) -> usize {
    let tiles = parse_input(input);

    let mut max_area = 0;

    for (&(x1, y1), &(x2, y2)) in tiles.iter().tuple_combinations() {
        let area = (((x2 as isize - x1 as isize).abs() + 1)
            * ((y2 as isize - y1 as isize).abs() + 1)) as usize;
        if area > max_area {
            max_area = area;
        }
    }

    max_area
}

pub fn part2(input: &str) -> usize {
    let tiles = parse_input(input);

    let mut lines: Vec<(&Point, &Point)> = tiles.windows(2).map(|w| (&w[0], &w[1])).collect();
    // add the line connecting the last and first tile
    lines.push((&tiles[tiles.len() - 1], &tiles[0]));

    let mut max_area = 0;

    for (&(x1, y1), &(x2, y2)) in tiles.iter().tuple_combinations() {
        let mut is_valid = true;

        // check if any line intersects the rectangle formed by (x1, y1) and (x2, y2)
        for ((lx1, ly1), (lx2, ly2)) in &lines {
            let min_x = x1.min(x2);
            let max_x = x1.max(x2);
            let min_y = y1.min(y2);
            let max_y = y1.max(y2);

            let line_min_x = (*lx1).min(*lx2);
            let line_max_x = (*lx1).max(*lx2);
            let line_min_y = (*ly1).min(*ly2);
            let line_max_y = (*ly1).max(*ly2);

            if min_x < line_max_x && max_x > line_min_x && min_y < line_max_y && max_y > line_min_y
            {
                is_valid = false;
                break;
            }
        }
        if !is_valid {
            continue;
        }

        let area = (((x2 as isize - x1 as isize).abs() + 1)
            * ((y2 as isize - y1 as isize).abs() + 1)) as usize;
        if area > max_area {
            max_area = area;
        }
    }

    max_area
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        7,1
        11,1
        11,7
        9,7
        9,5
        2,5
        2,3
        7,3
    "};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 50);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 4740155680);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 24);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 1543501936);
    }
}
