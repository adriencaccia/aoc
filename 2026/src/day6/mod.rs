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

// Light IDs go up to 2026
const LIGHT_COUNT: usize = 2027;

fn parse(input: &str) -> [Light; LIGHT_COUNT] {
    let mut lights = [[0u16; 5]; LIGHT_COUNT];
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
    lights
}

/// Number of wires from `start` to every light, `u16::MAX` for the unreached ones
fn distances_from(lights: &[Light], start: u16) -> [u16; LIGHT_COUNT] {
    let mut distances = [u16::MAX; LIGHT_COUNT];
    distances[start as usize] = 0;
    let mut queue = std::collections::VecDeque::from([start]);
    while let Some(id) = queue.pop_front() {
        for &neighbor in &lights[id as usize][..VISITED] {
            if neighbor != 0 && distances[neighbor as usize] == u16::MAX {
                distances[neighbor as usize] = distances[id as usize] + 1;
                queue.push_back(neighbor);
            }
        }
    }
    distances
}

pub fn part1(input: &str) -> u32 {
    let mut lights = parse(input);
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

/// Every whole (x, y) with |x - xᵢ| + |y - yᵢ| = dᵢ for each anchor (xᵢ, yᵢ, dᵢ), trying each
/// hypothesis on the signs of x - xᵢ and y - yᵢ, which turns the equations into linear ones
fn solve(anchors: [(i32, i32, i32); 3]) -> Vec<(i32, i32)> {
    let mut solutions = Vec::new();
    for signs in 0..64 {
        let sign = |bit: usize| if signs >> bit & 1 == 1 { 1 } else { -1 };
        // a * x + b * y = c for each anchor
        let equations: [(i32, i32, i32); 3] = std::array::from_fn(|index| {
            let (anchor_x, anchor_y, distance) = anchors[index];
            let (a, b) = (sign(index), sign(index + 3));
            (a, b, distance + a * anchor_x + b * anchor_y)
        });
        let holds = |x: i32, y: i32| {
            (0..3).all(|index| {
                let (anchor_x, anchor_y, _) = anchors[index];
                let (a, b, c) = equations[index];
                a * x + b * y == c && a * (x - anchor_x) >= 0 && b * (y - anchor_y) >= 0
            })
        };
        let candidates: Vec<(i32, i32)> =
            match [(0, 1), (0, 2), (1, 2)].into_iter().find_map(|(p, q)| {
                let det = equations[p].0 * equations[q].1 - equations[q].0 * equations[p].1;
                (det != 0).then_some((det, equations[p], equations[q]))
            }) {
                Some((det, first, second)) => {
                    let x_numerator = first.2 * second.1 - second.2 * first.1;
                    let y_numerator = first.0 * second.2 - second.0 * first.2;
                    if x_numerator % det != 0 || y_numerator % det != 0 {
                        continue;
                    }
                    vec![(x_numerator / det, y_numerator / det)]
                }
                // The three equations are parallel lines: walk the first one, within the
                // largest distance of every anchor
                None => {
                    let (a, b, c) = equations[0];
                    let reach = anchors
                        .iter()
                        .map(|&(_, _, distance)| distance)
                        .max()
                        .unwrap();
                    let (min_x, max_x) = anchors
                        .iter()
                        .fold((i32::MAX, i32::MIN), |(lo, hi), &(x, _, _)| {
                            (lo.min(x), hi.max(x))
                        });
                    (min_x - reach..=max_x + reach)
                        .map(|x| (x, b * (c - a * x)))
                        .collect()
                }
            };
        for (x, y) in candidates {
            if holds(x, y) && !solutions.contains(&(x, y)) {
                solutions.push((x, y));
            }
        }
    }
    solutions.sort_unstable();
    solutions
}

fn is_axis_aligned_square(points: [(i32, i32); 4]) -> bool {
    let (mut xs, mut ys) = (points.map(|(x, _)| x), points.map(|(_, y)| y));
    xs.sort_unstable();
    ys.sort_unstable();
    let (left, right, top, bottom) = (xs[0], xs[3], ys[0], ys[3]);
    right > left
        && right - left == bottom - top
        && [(left, top), (left, bottom), (right, top), (right, bottom)]
            .iter()
            .all(|corner| points.contains(corner))
}

/// Coordinates of `target` once lights 1, 2 and 3 sit at `positions`
fn locate(input: &str, target: u16, positions: [(i32, i32); 3]) -> String {
    let lights = parse(input);
    let anchor_distances: [[u16; LIGHT_COUNT]; 3] =
        std::array::from_fn(|index| distances_from(&lights, index as u16 + 1));
    let candidates_for = |id: u16| {
        solve(std::array::from_fn(|index| {
            let (x, y) = positions[index];
            (x, y, anchor_distances[index][id as usize] as i32)
        }))
    };

    // The grid's corners: one candidate each, forming a square with horizontal and vertical sides
    let corners: Vec<u16> = (0..LIGHT_COUNT as u16)
        .filter(|&id| neighbor_count(&lights[id as usize]) == 2)
        .collect();
    let corner_candidates: Vec<Vec<(i32, i32)>> = corners
        .iter()
        .map(|&corner| candidates_for(corner))
        .collect();
    let mut squares = Vec::new();
    for &first in &corner_candidates[0] {
        for &second in &corner_candidates[1] {
            for &third in &corner_candidates[2] {
                for &fourth in &corner_candidates[3] {
                    if is_axis_aligned_square([first, second, third, fourth]) {
                        squares.push([first, second, third, fourth]);
                    }
                }
            }
        }
    }
    let [square] = squares[..] else {
        panic!("expected one square of corners, found {squares:?}");
    };

    let target_distances = distances_from(&lights, target);
    let located: Vec<(i32, i32)> = candidates_for(target)
        .into_iter()
        .filter(|&(x, y)| {
            corners
                .iter()
                .zip(square)
                .all(|(&corner, (corner_x, corner_y))| {
                    (x - corner_x).abs() + (y - corner_y).abs()
                        == target_distances[corner as usize] as i32
                })
        })
        .collect();
    match located[..] {
        [(x, y)] => format!("{x},{y}"),
        _ => panic!("expected one position, found {located:?}"),
    }
}

pub fn part2(input: &str) -> String {
    locate(input, 2026, [(47, 30), (29, 59), (56, 35)])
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
        assert_eq!(
            locate(EXAMPLE_INPUT, 7, [(11, 20), (10, 22), (12, 20)]),
            "12,22"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), "36,53");
    }
}
