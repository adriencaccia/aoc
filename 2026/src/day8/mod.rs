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

/// The seed extended step by step until it holds at least `min_len` letters, and its length
fn extend(seed: &[u8], min_len: usize) -> ([u8; 2000], usize) {
    let mut letters = [0u8; 2000];
    let mut len = seed.len();
    letters[..len].copy_from_slice(seed);
    let mut step = 1;
    while len < min_len {
        let start = step - 1;
        for index in (start..start + step).rev() {
            letters[len] = letters[index];
            len += 1;
        }
        step += 1;
    }
    (letters, len)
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

pub fn part1(input: &str) -> String {
    let parameters = parse(input);
    let end = parameters.password_start - 1 + parameters.password_length;
    let (letters, _) = extend(parameters.seed, end);
    String::from_utf8(letters[parameters.password_start - 1..end].to_vec()).unwrap()
}

/// The letter at `position`, traced back through the steps until it lands in the seed
fn letter_at(seed: &[u8], mut position: usize) -> char {
    while position >= seed.len() {
        position = source(seed.len(), position);
    }
    seed[position] as char
}

pub fn part2(input: &str) -> String {
    let parameters = parse(input);
    let start = parameters.password_start - 1 + 100_000_000_000_000;
    (start..start + parameters.password_length)
        .map(|position| letter_at(parameters.seed, position))
        .collect()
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
