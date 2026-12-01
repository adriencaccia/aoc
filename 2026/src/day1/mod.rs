use rustc_hash::FxHashMap;

pub fn part1(input: &str) -> u32 {
    let mut counts: FxHashMap<u32, u32> = FxHashMap::default();
    for id in input.lines().map(|line| line.parse::<u32>().unwrap()) {
        *counts.entry(id).or_default() += 1;
    }
    let mut entries: Vec<(u32, u32)> = counts.into_iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    entries.iter().take(3).map(|(id, _)| id).product()
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 186276);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 16309368);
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
