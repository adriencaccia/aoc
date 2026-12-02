use rustc_hash::FxHashMap;

const COLORS: &[u8] = b"roygbv";
const COLOR_COUNT: u32 = COLORS.len() as u32;

fn color_indices() -> FxHashMap<u8, u32> {
    COLORS
        .iter()
        .enumerate()
        .map(|(index, &color)| (color, index as u32))
        .collect()
}

fn distance(previous: u32, current: u32) -> u32 {
    if current > previous {
        current - previous
    } else {
        COLOR_COUNT - previous.abs_diff(current)
    }
}

pub fn part1(input: &str) -> u32 {
    let color_index = color_indices();
    let mut previous = 0;
    let mut total = 0;
    for byte in input.trim_end().bytes() {
        let current = color_index[&byte];
        total += distance(previous, current);
        previous = current;
    }
    total
}

pub fn part2(input: &str) -> u32 {
    let color_index = color_indices();
    let mut counts: FxHashMap<u8, u32> = FxHashMap::default();
    for byte in input.trim_end().bytes() {
        *counts.entry(byte).or_default() += 1;
    }
    let mut previous = 0;
    let mut total = 0;
    for color in b"rvbgyo" {
        let Some(&count) = counts.get(color) else {
            continue;
        };
        let current = color_index[color];
        total += distance(previous, current) + COLOR_COUNT * (count - 1);
        previous = current;
    }
    total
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
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 5431);
    }
}
