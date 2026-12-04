fn min_pattern_len(line: &[u8]) -> u32 {
    let mut colors: Vec<u8> = line.iter().copied().filter(|&byte| byte != b'?').collect();
    colors.sort_unstable();
    colors.dedup();
    if colors.is_empty() {
        return 1;
    }
    let unknowns: Vec<usize> = (0..line.len())
        .filter(|&index| line[index] == b'?')
        .collect();
    let assignments = colors.len().pow(unknowns.len() as u32);
    let mut filled = line.to_vec();
    for len in colors.len()..=line.len() {
        for assignment in 0..assignments {
            let mut rest = assignment;
            for &index in &unknowns {
                filled[index] = colors[rest % colors.len()];
                rest /= colors.len();
            }
            if (0..line.len()).all(|index| filled[index] == filled[index % len]) {
                return len as u32;
            }
        }
    }
    unreachable!("no pattern found for {}", String::from_utf8_lossy(line))
}

pub fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|line| min_pattern_len(line.as_bytes()))
        .sum()
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
        assert_eq!(part1(EXAMPLE_INPUT), 16);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 8001);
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
