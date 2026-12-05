use rustc_hash::FxHashSet;

#[derive(Clone, Copy)]
enum Button {
    // The number to append and 10 to the power of its digit count
    Append(u64, u64),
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
            number => Button::Append(parse_number(number), 10u64.pow(number.len() as u32)),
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

#[inline(always)]
fn press(value: u64, button: Button) -> u64 {
    match button {
        Button::Append(number, _) if value == 0 => number,
        Button::Append(number, scale) => value * scale + number,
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

#[inline(always)]
fn press_all<T: Copy + Into<u64>>(
    frontier: &[T],
    next: &mut Vec<T>,
    visit: &mut impl FnMut(u64) -> Option<T>,
    button: Button,
) {
    for &value in frontier {
        if let Some(pressed) = visit(press(value.into(), button)) {
            next.push(pressed);
        }
    }
}

/// Breadth-first search from `start`, at most `rounds` presses deep; `visit` marks a pressed
/// value as reached and returns it, as stored in the frontier, when it is new
fn search<T: Copy + Into<u64>>(
    buttons: &[Button],
    start: T,
    rounds: usize,
    capacity: usize,
    mut visit: impl FnMut(u64) -> Option<T>,
) {
    let mut frontier = Vec::with_capacity(capacity);
    frontier.push(start);
    let mut next = Vec::with_capacity(capacity);
    for _ in 0..rounds {
        if frontier.is_empty() {
            break;
        }
        for &button in buttons {
            // One loop per kind of button, so the compiler can inline `press` with its match resolved
            match button {
                Button::Append(..) => press_all(&frontier, &mut next, &mut visit, button),
                Button::Multiply(_) => press_all(&frontier, &mut next, &mut visit, button),
                Button::Divide(_) => press_all(&frontier, &mut next, &mut visit, button),
                Button::Replace(..) => press_all(&frontier, &mut next, &mut visit, button),
                Button::Octal => press_all(&frontier, &mut next, &mut visit, button),
                Button::Backspace => press_all(&frontier, &mut next, &mut visit, button),
            }
        }
        std::mem::swap(&mut frontier, &mut next);
        next.clear();
    }
}

pub fn part1(input: &str) -> u64 {
    let buttons = parse(input);
    let mut reached = FxHashSet::default();
    reached.insert(0);
    search(&buttons, 0u64, 3, 1024, |value| {
        reached.insert(value).then_some(value)
    });
    reached.into_iter().sum()
}

// The screen shows at most four digits
const SCREEN_VALUES: usize = 10_000;

pub fn part2(input: &str) -> u64 {
    let buttons = parse(input);
    let mut reached = [0u64; SCREEN_VALUES.div_ceil(64)];
    reached[0] = 1;
    search(&buttons, 0u16, usize::MAX, SCREEN_VALUES, |value| {
        let index = value as usize;
        if index >= SCREEN_VALUES || reached[index / 64] >> (index % 64) & 1 == 1 {
            return None;
        }
        reached[index / 64] |= 1 << (index % 64);
        Some(index as u16)
    });
    let mut sum = 0;
    for (word_index, &word) in reached.iter().enumerate() {
        let mut bits = word;
        while bits != 0 {
            sum += (word_index * 64) as u64 + bits.trailing_zeros() as u64;
            bits &= bits - 1;
        }
    }
    sum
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
        assert_eq!(press(0, Button::Append(3, 10)), 3);
        assert_eq!(press(3, Button::Append(3, 10)), 33);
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
