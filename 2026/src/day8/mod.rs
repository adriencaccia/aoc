struct Parameters<'a> {
    seed: &'a [u8],
    // 1-based, as in the input
    password_start: usize,
    password_length: usize,
}

fn parse_number(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .fold(0, |number, &digit| number * 10 + (digit - b'0') as usize)
}

fn parse(input: &str) -> Parameters<'_> {
    let mut values = input
        .as_bytes()
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| &line[line.iter().position(|&byte| byte == b':').unwrap() + 2..]);
    Parameters {
        seed: values.next().unwrap(),
        password_start: parse_number(values.next().unwrap()),
        password_length: parse_number(values.next().unwrap()),
    }
}

pub fn part1(input: &str) -> String {
    let parameters = parse(input);
    let end = parameters.password_start - 1 + parameters.password_length;
    let mut letters = [0u8; 2000];
    let mut len = parameters.seed.len();
    letters[..len].copy_from_slice(parameters.seed);
    let mut step = 1;
    while len < end {
        let start = step - 1;
        for index in (start..start + step).rev() {
            letters[len] = letters[index];
            len += 1;
        }
        step += 1;
    }
    String::from_utf8(letters[parameters.password_start - 1..end].to_vec()).unwrap()
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), "dceacbed");
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), "mhsvkpmhfdvksdpm");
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
