use rustc_hash::FxHashMap;

const COLORS: &[u8] = b"roygbv";

pub fn part1(input: &str) -> u32 {
    let color_index: FxHashMap<u8, u32> = COLORS
        .iter()
        .enumerate()
        .map(|(index, &color)| (color, index as u32))
        .collect();
    let color_count = COLORS.len() as u32;
    let mut previous = 0;
    let mut distance = 0;
    for byte in input.trim_end().bytes() {
        let current = color_index[&byte];
        distance += if current > previous {
            current - previous
        } else {
            color_count - previous.abs_diff(current)
        };
        previous = current;
    }
    distance
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        obbvb
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 3270);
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
