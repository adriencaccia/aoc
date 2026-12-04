/// Whether repeating some pattern of `len` colors produces `barcode`, filling the pattern's `?`
/// with the colors met in later repetitions; `pattern` is a scratch buffer
fn fits_pattern_len(barcode: &[u8], len: usize, pattern: &mut Vec<u8>) -> bool {
    pattern.clear();
    pattern.extend_from_slice(&barcode[..len]);
    for block in barcode[len..].chunks(len) {
        for (slot, &color) in pattern.iter_mut().zip(block) {
            if color == b'?' {
                continue;
            }
            if *slot == b'?' {
                *slot = color;
            } else if *slot != color {
                return false;
            }
        }
    }
    true
}

fn shortest_pattern_len(barcode: &[u8], pattern: &mut Vec<u8>) -> u32 {
    (1..=barcode.len())
        .find(|&len| fits_pattern_len(barcode, len, pattern))
        .unwrap() as u32
}

pub fn part1(input: &str) -> u32 {
    let mut pattern = Vec::with_capacity(8);
    input
        .as_bytes()
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| shortest_pattern_len(line, &mut pattern))
        .sum()
}

pub fn part2(input: &str) -> u32 {
    let barcode: Vec<u8> = input.bytes().filter(|&byte| byte != b'\n').collect();
    shortest_pattern_len(&barcode, &mut Vec::with_capacity(barcode.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
        assert_eq!(part1(EXAMPLE_INPUT), 16);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 8001);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(
            part2(indoc! {"
                rro??
                ?g
                ?g???
                ??r?????
                ??g?
                ??
                yy?v?o
                ???v
                b?g??
                ?y??v?or
                ????r?o
                ??
                ?????
                ?r??v?r
            "}),
            16
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 1597);
    }
}
