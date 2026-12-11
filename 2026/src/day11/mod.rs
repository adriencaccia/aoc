enum Operation {
    // acc = acc + X
    Add(i64),
    // acc = X - acc
    SubtractFrom(i64),
}

enum Condition {
    Below(i64),
    Above(i64),
}

impl Operation {
    /// Values the operation maps into the range `low..=high`
    fn inverse(&self, (low, high): (i64, i64)) -> (i64, i64) {
        match *self {
            Operation::Add(number) => (low - number, high - number),
            Operation::SubtractFrom(number) => (number - high, number - low),
        }
    }
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn run(&self, acc: i64) -> i64 {
        match self.condition {
            Some(Condition::Below(limit)) if acc >= limit => return acc,
            Some(Condition::Above(limit)) if acc <= limit => return acc,
            _ => {}
        }
        match self.operation {
            Operation::Add(number) => acc + number,
            Operation::SubtractFrom(number) => number - acc,
        }
    }
}

/// Parses a possibly negative number at the start of `bytes`, returning it and the bytes after it
fn parse_number(bytes: &[u8]) -> (i64, &[u8]) {
    let (sign, digits) = match bytes {
        [b'-', rest @ ..] => (-1, rest),
        _ => (1, bytes),
    };
    let length = digits
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    let number = digits[..length]
        .iter()
        .fold(0, |number, &digit| number * 10 + (digit - b'0') as i64);
    (sign * number, &digits[length..])
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .as_bytes()
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            let line = &line[b"acc = ".len()..];
            let (operation, rest) = match line.strip_prefix(b"acc + ") {
                Some(rest) => {
                    let (number, rest) = parse_number(rest);
                    (Operation::Add(number), rest)
                }
                None => {
                    let (number, rest) = parse_number(line);
                    (Operation::SubtractFrom(number), &rest[b" - acc".len()..])
                }
            };
            // " if acc < Y" or " if acc > Y"
            let condition = rest.strip_prefix(b" if acc ").map(|condition| {
                let (limit, _) = parse_number(&condition[2..]);
                match condition[0] {
                    b'<' => Condition::Below(limit),
                    _ => Condition::Above(limit),
                }
            });
            Instruction {
                operation,
                condition,
            }
        })
        .collect()
}

// The item number of the official North Pole hard copy of pi
const PI_ITEM: i64 = 2026;

pub fn part1(input: &str) -> i64 {
    parse(input)
        .iter()
        .fold(PI_ITEM, |acc, instruction| instruction.run(acc))
}

// The input's walk ends with 78956 ranges
const MAX_RANGES: usize = 1 << 17;

/// Appends the parts of increasing `ranges` within `low..=high`, merging those that touch
fn extend_within(
    target: &mut Vec<(i64, i64)>,
    ranges: impl Iterator<Item = (i64, i64)>,
    (low, high): (i64, i64),
) {
    for (start, end) in ranges {
        let (start, end) = (start.max(low), end.min(high));
        if start > end {
            continue;
        }
        match target.last_mut() {
            Some(last) if start <= last.1 + 1 => last.1 = last.1.max(end),
            _ => target.push((start, end)),
        }
    }
}

/// Walks the program backwards from the item number, keeping the increasing ranges of values that
/// lead to it
pub fn part2(input: &str) -> u64 {
    let mut ranges = Vec::with_capacity(MAX_RANGES);
    ranges.push((PI_ITEM, PI_ITEM));
    let mut before = Vec::with_capacity(MAX_RANGES);
    for instruction in parse(input).iter().rev() {
        before.clear();
        // Values that ran the instruction and values that skipped it lie on either side of its
        // limit, so each part follows the other
        let (ran, skipped) = match instruction.condition {
            None => ((i64::MIN, i64::MAX), None),
            Some(Condition::Below(limit)) => ((i64::MIN, limit - 1), Some((limit, i64::MAX))),
            Some(Condition::Above(limit)) => ((limit + 1, i64::MAX), Some((i64::MIN, limit))),
        };
        let extend_ran = |before: &mut Vec<_>| {
            let inverse = |&range| instruction.operation.inverse(range);
            match instruction.operation {
                Operation::Add(_) => extend_within(before, ranges.iter().map(inverse), ran),
                // Subtracting from a number reverses the order of the ranges
                Operation::SubtractFrom(_) => {
                    extend_within(before, ranges.iter().rev().map(inverse), ran)
                }
            }
        };
        match (&instruction.condition, skipped) {
            (Some(Condition::Above(_)), Some(skipped)) => {
                extend_within(&mut before, ranges.iter().copied(), skipped);
                extend_ran(&mut before);
            }
            (_, skipped) => {
                extend_ran(&mut before);
                if let Some(skipped) = skipped {
                    extend_within(&mut before, ranges.iter().copied(), skipped);
                }
            }
        }
        std::mem::swap(&mut ranges, &mut before);
    }
    ranges
        .iter()
        .map(|(low, high)| (high - low + 1) as u64)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 3545);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 9104620);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 40);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 165945186121400);
    }
}
