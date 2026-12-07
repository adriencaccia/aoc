use rustc_hash::FxHashMap;

enum Location<'a> {
    Coordinates(i32, i32),
    From(&'a [u8], (i32, i32)),
    Between(&'a [u8], &'a [u8]),
}

fn parse_number(bytes: &[u8]) -> i32 {
    let (sign, digits) = match bytes[0] {
        b'-' => (-1, &bytes[1..]),
        b'+' => (1, &bytes[1..]),
        _ => (1, bytes),
    };
    sign * digits
        .iter()
        .fold(0, |number, &digit| number * 10 + (digit - b'0') as i32)
}

fn parse_pair(bytes: &[u8]) -> (i32, i32) {
    let comma = bytes.iter().position(|&byte| byte == b',').unwrap();
    (
        parse_number(&bytes[..comma]),
        parse_number(&bytes[comma + 1..]),
    )
}

fn parse(input: &str) -> FxHashMap<&[u8], Location<'_>> {
    input
        .as_bytes()
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            let words: Vec<&[u8]> = line.split(|&byte| byte == b' ').collect();
            let location = match words[2] {
                b"at" => {
                    let (x, y) = parse_pair(words[3]);
                    Location::Coordinates(x, y)
                }
                b"between" => Location::Between(words[3], words[5]),
                offset => Location::From(words[4], parse_pair(offset)),
            };
            (words[0], location)
        })
        .collect()
}

fn resolve(locations: &FxHashMap<&[u8], Location>, name: &[u8]) -> (i32, i32) {
    match locations[name] {
        Location::Coordinates(x, y) => (x, y),
        Location::From(origin, (dx, dy)) => {
            let (x, y) = resolve(locations, origin);
            (x + dx, y + dy)
        }
        Location::Between(first, second) => {
            let (first_x, first_y) = resolve(locations, first);
            let (second_x, second_y) = resolve(locations, second);
            ((first_x + second_x) / 2, (first_y + second_y) / 2)
        }
    }
}

pub fn part1(input: &str) -> String {
    let (x, y) = resolve(&parse(input), b"SHOVEL");
    format!("{x},{y}")
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), "10185,13797");
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), "16570,19483");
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
