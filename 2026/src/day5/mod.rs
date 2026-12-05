use itertools::Itertools;
use rustc_hash::FxHashSet;

#[derive(Clone, Copy)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse_number(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |number, &digit| number * 10 + (digit - b'0') as u64)
}

fn parse(input: &str) -> Vec<Button> {
    input
        .trim_end()
        .as_bytes()
        .split(|&byte| byte == b' ')
        .map(|token| match &token[1..token.len() - 1] {
            b"oct" => Button::Octal,
            b"bksp" => Button::Backspace,
            [b'*', number @ ..] => Button::Multiply(parse_number(number)),
            [b'/', number @ ..] => Button::Divide(parse_number(number)),
            [from, b'-', b'>', to] => Button::Replace(from - b'0', to - b'0'),
            number => Button::Append(parse_number(number)),
        })
        .collect()
}

/// Rebuilds `value` from its digits in `from_base`, read as digits in `to_base`, mapping each digit
fn map_digits(mut value: u64, from_base: u64, to_base: u64, map: impl Fn(u64) -> u64) -> u64 {
    let mut result = 0;
    let mut place = 1;
    loop {
        result += map(value % from_base) * place;
        place *= to_base;
        value /= from_base;
        if value == 0 {
            return result;
        }
    }
}

fn press(value: u64, button: Button) -> u64 {
    match button {
        Button::Append(number) if value == 0 => number,
        Button::Append(number) => {
            let mut shifted = value;
            let mut rest = number;
            loop {
                shifted *= 10;
                rest /= 10;
                if rest == 0 {
                    break shifted + number;
                }
            }
        }
        Button::Multiply(number) => value * number,
        Button::Divide(number) => value / number,
        Button::Replace(from, to) => map_digits(value, 10, 10, |digit| {
            if digit == from as u64 {
                to as u64
            } else {
                digit
            }
        }),
        Button::Octal => map_digits(value, 8, 10, |digit| digit),
        Button::Backspace => value / 10,
    }
}

pub fn part1(input: &str) -> u64 {
    let buttons = parse(input);
    let mut reachable = FxHashSet::default();
    for presses in 0..=3 {
        for sequence in std::iter::repeat_n(buttons.iter(), presses).multi_cartesian_product() {
            reachable.insert(
                sequence
                    .into_iter()
                    .fold(0, |value, &button| press(value, button)),
            );
        }
    }
    reachable.into_iter().sum()
}

// The screen shows at most four digits
const SCREEN_VALUES: usize = 10_000;

pub fn part2(input: &str) -> u64 {
    let buttons = parse(input);
    let mut reached = [false; SCREEN_VALUES];
    reached[0] = true;
    let mut frontier = vec![0];
    let mut next = Vec::new();
    while !frontier.is_empty() {
        for &value in &frontier {
            for &button in &buttons {
                let pressed = press(value, button);
                if (pressed as usize) < SCREEN_VALUES && !reached[pressed as usize] {
                    reached[pressed as usize] = true;
                    next.push(pressed);
                }
            }
        }
        std::mem::swap(&mut frontier, &mut next);
        next.clear();
    }
    (0..SCREEN_VALUES as u64)
        .filter(|&value| reached[value as usize])
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        [9] [*9] [/2] [1->9] [oct] [bksp]
"};

    #[test]
    fn test_press() {
        assert_eq!(press(0, Button::Append(3)), 3);
        assert_eq!(press(3, Button::Append(3)), 33);
        assert_eq!(press(0, Button::Multiply(11)), 0);
        assert_eq!(press(123, Button::Multiply(11)), 1353);
        assert_eq!(press(118, Button::Divide(7)), 16);
        assert_eq!(press(16, Button::Divide(7)), 2);
        assert_eq!(press(101, Button::Replace(1, 8)), 808);
        assert_eq!(press(0, Button::Replace(0, 8)), 8);
        assert_eq!(press(123, Button::Octal), 173);
        assert_eq!(press(173, Button::Octal), 255);
        assert_eq!(press(26, Button::Backspace), 2);
        assert_eq!(press(2, Button::Backspace), 0);
        assert_eq!(press(0, Button::Backspace), 0);
    }

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 4268);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 19953);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 35332647);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 39567867);
    }
}
