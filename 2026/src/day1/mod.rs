// The biggest ID in the input is 999
const ID_COUNT: usize = 1000;

fn for_each_id(input: &str, mut on_id: impl FnMut(usize)) {
    let mut id = 0;
    for &byte in input.as_bytes() {
        if byte == b'\n' {
            on_id(id);
            id = 0;
        } else {
            id = id * 10 + (byte - b'0') as usize;
        }
    }
}

pub fn part1(input: &str) -> u32 {
    let mut counts = [0u16; ID_COUNT];
    // IDs sorted by decreasing count; ID 0 never appears, so its count stays 0
    let mut top = [0usize; 3];
    for_each_id(input, |id| {
        counts[id] += 1;
        let count = counts[id];
        let mut pos = match top.iter().position(|&top_id| top_id == id) {
            Some(pos) => pos,
            None if count > counts[top[2]] => {
                top[2] = id;
                2
            }
            None => return,
        };
        while pos > 0 && counts[top[pos - 1]] < count {
            top.swap(pos, pos - 1);
            pos -= 1;
        }
    });
    top.iter().map(|&id| id as u32).product()
}

pub fn part2(input: &str) -> u32 {
    let mut counts = [0u16; ID_COUNT];
    for_each_id(input, |id| counts[id] += 1);
    // (count, ID) sorted by increasing count
    let mut bottom = [(u16::MAX, 0u32); 3];
    for (id, &count) in counts.iter().enumerate() {
        if count == 0 || count >= bottom[2].0 {
            continue;
        }
        bottom[2] = (count, id as u32);
        let mut pos = 2;
        while pos > 0 && bottom[pos - 1].0 > count {
            bottom.swap(pos, pos - 1);
            pos -= 1;
        }
    }
    bottom.iter().map(|&(_, id)| id).product()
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
