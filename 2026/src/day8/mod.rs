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

/// Letters in the string before step `step` runs: the seed, then 1 + 2 + ... + (step - 1)
fn length_before(seed_len: usize, step: usize) -> usize {
    seed_len + step * (step - 1) / 2
}

/// The earlier position that the letter at `position` was copied from
fn source(seed_len: usize, position: usize) -> usize {
    // The step that wrote `position`: the last one starting at or before it
    let mut step = (2 * (position - seed_len)).isqrt() + 1;
    while length_before(seed_len, step) > position {
        step -= 1;
    }
    while length_before(seed_len, step + 1) <= position {
        step += 1;
    }
    // Step `step` appends the letters from `step - 1` to `2 * step - 2`, reversed
    2 * step - 2 - (position - length_before(seed_len, step))
}

/// The letter at `position`, traced back through the steps until it lands in the seed
fn letter_at(seed: &[u8], mut position: usize) -> char {
    while position >= seed.len() {
        position = source(seed.len(), position);
    }
    seed[position] as char
}

/// The password, `password_start` moved by `offset`
fn password(input: &str, offset: usize) -> String {
    let parameters = parse(input);
    let start = parameters.password_start - 1 + offset;
    (start..start + parameters.password_length)
        .map(|position| letter_at(parameters.seed, position))
        .collect()
}

pub fn part1(input: &str) -> String {
    password(input, 0)
}

pub fn part2(input: &str) -> String {
    password(input, 100_000_000_000_000)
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
        assert_eq!(part2(EXAMPLE_INPUT), "edebcaac");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), "vkpmshfdvkppdshf");
    }
}
