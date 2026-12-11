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

/// The values `sign * value + offset` of stored values
#[derive(Clone, Copy)]
struct Map {
    sign: i64,
    offset: i64,
}

const IDENTITY: Map = Map { sign: 1, offset: 0 };

impl Map {
    fn apply(&self, (low, high): (i64, i64)) -> (i64, i64) {
        if self.sign == 1 {
            (low + self.offset, high + self.offset)
        } else {
            (self.offset - high, self.offset - low)
        }
    }
}

impl Operation {
    /// The map to the values the operation turns into those of `map`
    fn undo(&self, map: Map) -> Map {
        match *self {
            Operation::Add(number) => Map {
                offset: map.offset - number,
                ..map
            },
            Operation::SubtractFrom(number) => Map {
                sign: -map.sign,
                offset: number - map.offset,
            },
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

/// Parses the possibly negative number at `position`, moving past it
fn parse_number(bytes: &[u8], position: &mut usize) -> i64 {
    let negative = bytes[*position] == b'-';
    if negative {
        *position += 1;
    }
    let mut number = 0;
    while let Some(&digit @ b'0'..=b'9') = bytes.get(*position) {
        number = number * 10 + (digit - b'0') as i64;
        *position += 1;
    }
    if negative { -number } else { number }
}

/// The instructions, parsed in one pass over the input
fn instructions(input: &str) -> impl Iterator<Item = Instruction> + '_ {
    let bytes = input.as_bytes();
    let mut position = 0;
    std::iter::from_fn(move || {
        if position >= bytes.len() {
            return None;
        }
        position += b"acc = ".len();
        let operation = if bytes[position] == b'a' {
            position += b"acc + ".len();
            Operation::Add(parse_number(bytes, &mut position))
        } else {
            let number = parse_number(bytes, &mut position);
            position += b" - acc".len();
            Operation::SubtractFrom(number)
        };
        // " if acc < Y" or " if acc > Y"
        let condition = (bytes[position] == b' ').then(|| {
            position += b" if acc ".len();
            let comparison = bytes[position];
            position += b"< ".len();
            let limit = parse_number(bytes, &mut position);
            match comparison {
                b'<' => Condition::Below(limit),
                _ => Condition::Above(limit),
            }
        });
        // The newline
        position += 1;
        Some(Instruction {
            operation,
            condition,
        })
    })
}

// The item number of the official North Pole hard copy of pi
const PI_ITEM: i64 = 2026;

pub fn part1(input: &str) -> i64 {
    instructions(input).fold(PI_ITEM, |acc, instruction| instruction.run(acc))
}

// The input's walk ends with 78956 ranges
const MAX_RANGES: usize = 1 << 17;

impl Condition {
    /// The values that ran the instruction and those that skipped it, in increasing order: each
    /// part lies on its side of the limit, with the map of its stored values
    fn parts(&self, ran: Map, skipped: Map) -> [(Map, (i64, i64)); 2] {
        match *self {
            Condition::Below(limit) => [(ran, (i64::MIN, limit - 1)), (skipped, (limit, i64::MAX))],
            Condition::Above(limit) => [(skipped, (i64::MIN, limit)), (ran, (limit + 1, i64::MAX))],
        }
    }
}

/// Visits, in increasing order, the mapped values of increasing `ranges` within `low..=high`
fn for_each_within(
    ranges: &[(i64, i64)],
    map: Map,
    (low, high): (i64, i64),
    mut visit: impl FnMut(i64, i64),
) {
    let mut clip = |start: i64, end: i64| {
        let (start, end) = (start.max(low), end.min(high));
        if start <= end {
            visit(start, end);
        }
    };
    // Only the ranges mapped into `low..=high` are visited, found by binary search
    if map.sign == 1 {
        let first = ranges.partition_point(|&(_, end)| end < low.saturating_sub(map.offset));
        let last = ranges.partition_point(|&(start, _)| start <= high.saturating_sub(map.offset));
        for &(start, end) in &ranges[first..last] {
            clip(start + map.offset, end + map.offset);
        }
    } else {
        let first = ranges.partition_point(|&(_, end)| end < map.offset.saturating_sub(high));
        let last = ranges.partition_point(|&(start, _)| start <= map.offset.saturating_sub(low));
        for &(start, end) in ranges[first..last].iter().rev() {
            clip(map.offset - end, map.offset - start);
        }
    }
}

/// Walks the program backwards from the item number, keeping the increasing ranges of values that
/// lead to it: unconditional instructions only change how they map to the values, and the two
/// earliest conditions' ranges are only counted
pub fn part2(input: &str) -> u64 {
    let mut ranges = Vec::with_capacity(MAX_RANGES);
    ranges.push((PI_ITEM, PI_ITEM));
    let mut before: Vec<(i64, i64)> = Vec::with_capacity(MAX_RANGES);
    let mut map = IDENTITY;
    // Every line is longer than "acc = acc + 0"
    let mut program = Vec::with_capacity(input.len() / b"acc = acc + 0\n".len());
    program.extend(instructions(input));
    let mut conditions = program
        .iter()
        .enumerate()
        .filter(|(_, instruction)| instruction.condition.is_some())
        .map(|(index, _)| index);
    let (earliest, second) = (conditions.next().unwrap(), conditions.next().unwrap());
    for instruction in program[second + 1..].iter().rev() {
        let ran = instruction.operation.undo(map);
        let Some(condition) = &instruction.condition else {
            map = ran;
            continue;
        };
        before.clear();
        for (part_map, bounds) in condition.parts(ran, map) {
            for_each_within(&ranges, part_map, bounds, |start, end| {
                match before.last_mut() {
                    // Merges ranges that touch
                    Some(last) if start <= last.1 + 1 => last.1 = last.1.max(end),
                    _ => before.push((start, end)),
                }
            });
        }
        std::mem::swap(&mut ranges, &mut before);
        map = IDENTITY;
    }
    // The unconditional instructions between the two earliest conditions
    let between = program[earliest + 1..second]
        .iter()
        .rev()
        .fold(IDENTITY, |map, instruction| instruction.operation.undo(map));
    let earliest = &program[earliest];
    let earliest_parts = earliest
        .condition
        .as_ref()
        .unwrap()
        .parts(earliest.operation.undo(between), between);
    let second = &program[second];
    let mut count = 0;
    for (part_map, bounds) in second
        .condition
        .as_ref()
        .unwrap()
        .parts(second.operation.undo(map), map)
    {
        for_each_within(&ranges, part_map, bounds, |start, end| {
            for (map, (low, high)) in earliest_parts {
                let (start, end) = map.apply((start, end));
                let (start, end) = (start.max(low), end.min(high));
                if start <= end {
                    count += (end - start + 1) as u64;
                }
            }
        });
    }
    count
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
