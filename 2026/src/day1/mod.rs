// The biggest ID in the input is 999
const ID_COUNT: usize = 1000;

fn count_ids(input: &str) -> [u16; ID_COUNT] {
    let mut counts = [0u16; ID_COUNT];
    let mut id = 0;
    for &byte in input.as_bytes() {
        if byte == b'\n' {
            counts[id] += 1;
            id = 0;
        } else {
            id = id * 10 + (byte - b'0') as usize;
        }
    }
    counts
}

/// Multiplies the three IDs whose counts rank first, `worst` ranking below any real count
fn product_of_first_three(
    counts: &[u16; ID_COUNT],
    worst: u16,
    ranks_before: impl Fn(u16, u16) -> bool,
) -> u32 {
    // (count, ID) in rank order
    let mut first = [(worst, 0u32); 3];
    for (id, &count) in counts.iter().enumerate() {
        if !ranks_before(count, first[2].0) {
            continue;
        }
        first[2] = (count, id as u32);
        let mut pos = 2;
        while pos > 0 && ranks_before(count, first[pos - 1].0) {
            first.swap(pos, pos - 1);
            pos -= 1;
        }
    }
    first.iter().map(|&(_, id)| id).product()
}

pub fn part1(input: &str) -> u32 {
    product_of_first_three(&count_ids(input), 0, |count, other| count > other)
}

pub fn part2(input: &str) -> u32 {
    product_of_first_three(&count_ids(input), u16::MAX, |count, other| {
        count != 0 && count < other
    })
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
        assert_eq!(part2(EXAMPLE_INPUT), 193050);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 60294190);
    }
}
