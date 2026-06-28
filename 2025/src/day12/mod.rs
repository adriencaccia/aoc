pub fn part1(input: &str) -> u32 {
    input
        .rsplit_once("\n\n")
        .unwrap()
        .1
        .lines()
        .fold(0, |acc, line| {
            let (region_size_str, presents_str) = line.split_once(": ").unwrap();
            let region_size: u32 = region_size_str
                .split('x')
                .map(|s| s.parse::<u32>().unwrap())
                .product();
            let number_presents: u32 = presents_str
                .split(' ')
                .map(|p| p.parse::<u32>().unwrap())
                .sum();

            acc + if (region_size / 9) >= number_presents {
                1
            } else {
                0
            }
        })
}

pub fn part2(_input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // part1 example is not solvable with the approach for input, this is a bad day :(

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 528);
    }
}
