// The biggest ID in the input is 999, and no ID appears more than 255 times
const ID_COUNT: usize = 1000;

fn count_ids(input: &str) -> [u8; ID_COUNT] {
    let bytes = input.as_bytes();
    match bytes.iter().position(|&byte| byte == b'\n') {
        Some(2) => count_ids_of_width::<2>(bytes),
        Some(3) => count_ids_of_width::<3>(bytes),
        width => panic!("unsupported ID width {width:?}"),
    }
}

fn count_ids_of_width<const DIGITS: usize>(bytes: &[u8]) -> [u8; ID_COUNT] {
    let mut counts = [0u8; ID_COUNT];
    for line in bytes.chunks_exact(DIGITS + 1) {
        let id = line[..DIGITS]
            .iter()
            .fold(0, |id, &digit| id * 10 + (digit - b'0') as usize);
        counts[id] += 1;
    }
    counts
}

/// Multiplies the three IDs whose counts rank first, `worst` ranking below any real count
fn product_of_first_three(
    counts: &[u8; ID_COUNT],
    worst: u8,
    ranks_before: impl Fn(u8, u8) -> bool,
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
    product_of_first_three(&count_ids(input), u8::MAX, |count, other| {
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
