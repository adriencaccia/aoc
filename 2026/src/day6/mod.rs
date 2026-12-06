// Per light: the IDs of its up to 4 neighbors (0 for none, IDs start at 1), then whether it
// was visited
type Light = [u16; 5];
const VISITED: usize = 4;

fn connect(lights: &mut [Light], from: u16, to: u16) {
    let neighbors = &mut lights[from as usize][..VISITED];
    if !neighbors.contains(&to) {
        let slot = neighbors.iter().position(|&id| id == 0).unwrap();
        neighbors[slot] = to;
    }
}

fn neighbor_count(light: &Light) -> usize {
    light[..VISITED].iter().filter(|&&id| id != 0).count()
}

pub fn part1(input: &str) -> u32 {
    let mut lights = [[0u16; 5]; 2027];
    for line in input.as_bytes().split(|&byte| byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        let dash = line.iter().position(|&byte| byte == b'-').unwrap();
        let id = parse_id(&line[..dash]);
        for other in line[dash + 1..].split(|&byte| byte == b',') {
            let other = parse_id(other);
            connect(&mut lights, id, other);
            connect(&mut lights, other, id);
        }
    }

    let mut frontier: Vec<u16> = (0..lights.len() as u16)
        .filter(|&id| neighbor_count(&lights[id as usize]) == 2)
        .collect();
    for &id in &frontier {
        lights[id as usize][VISITED] = 1;
    }
    loop {
        if frontier.len() == 1 {
            return frontier[0] as u32;
        }
        let mut next = Vec::new();
        for &id in &frontier {
            for slot in 0..VISITED {
                let neighbor = lights[id as usize][slot];
                if neighbor != 0 && lights[neighbor as usize][VISITED] == 0 {
                    lights[neighbor as usize][VISITED] = 1;
                    next.push(neighbor);
                }
            }
        }
        frontier = next;
    }
}

fn parse_id(bytes: &[u8]) -> u16 {
    bytes
        .iter()
        .fold(0, |id, &digit| id * 10 + (digit - b'0') as u16)
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 6);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 972);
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
