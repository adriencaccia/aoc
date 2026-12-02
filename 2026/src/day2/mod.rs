const COLOR_COUNT: u32 = 6;

fn color_index(byte: u8) -> u32 {
    match byte {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(previous: u32, current: u32) -> u32 {
    if current > previous {
        current - previous
    } else {
        COLOR_COUNT - previous.abs_diff(current)
    }
}

pub fn part1(input: &str) -> u32 {
    let mut previous = 0;
    let mut total = 0;
    for byte in input.trim_end().bytes() {
        let current = color_index(byte);
        total += distance(previous, current);
        previous = current;
    }
    total
}

pub fn part2(input: &str) -> u32 {
    let mut counts = [0u32; COLOR_COUNT as usize];
    for byte in input.trim_end().bytes() {
        counts[color_index(byte) as usize] += 1;
    }
    let mut previous = 0;
    let mut total = 0;
    // red, violet, blue, green, yellow, orange
    for current in [0, 5, 4, 3, 2, 1] {
        let count = counts[current as usize];
        if count == 0 {
            continue;
        }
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
