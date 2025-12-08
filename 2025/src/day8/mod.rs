use std::collections::HashSet;

use itertools::Itertools;

struct ParseInputResult(Vec<(u32, u32, u32)>, Vec<(usize, usize, f64)>);

fn parse_input(input: &str) -> ParseInputResult {
    let boxes: Vec<(u32, u32, u32)> = input
        .lines()
        .map(|line| {
            let coords: Vec<u32> = line
                .split(',')
                .map(|num| num.trim().parse().unwrap())
                .collect();
            (coords[0], coords[1], coords[2])
        })
        .collect();

    // (index1, index2, distance)
    let mut box_pairs: Vec<(usize, usize, f64)> = boxes
        .iter()
        .enumerate()
        .flat_map(|(i, &(x1, y1, z1))| {
            boxes
                .iter()
                .enumerate()
                .filter_map(move |(j, &(x2, y2, z2))| {
                    if i < j {
                        // compute euclidean distance
                        let dist = (((x2 as isize - x1 as isize).pow(2)
                            + (y2 as isize - y1 as isize).pow(2)
                            + (z2 as isize - z1 as isize).pow(2))
                            as f64)
                            .sqrt();
                        Some((i, j, dist))
                    } else {
                        None
                    }
                })
        })
        .collect();

    box_pairs.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());

    ParseInputResult(boxes, box_pairs)
}

fn junction_boxes(i: usize, j: usize, circuits: &mut Vec<HashSet<usize>>) {
    let circuit_i = circuits.iter().position(|set| set.contains(&i));
    let circuit_j = circuits.iter().position(|set| set.contains(&j));

    match (circuit_i, circuit_j) {
        (Some(ci), Some(cj)) if ci != cj => {
            // Merge circuits
            let boxes_i = circuits.remove(ci);
            let boxes_j = circuits.remove(if cj > ci { cj - 1 } else { cj });
            let mut merged_boxes = boxes_i;
            merged_boxes.extend(boxes_j);
            circuits.push(merged_boxes);
        }
        (Some(ci), None) => {
            // Add box j to circuit i
            circuits[ci].insert(j);
        }
        (None, Some(cj)) => {
            // Add box i to circuit j
            circuits[cj].insert(i);
        }
        (None, None) => {
            // Create new circuit
            circuits.push(HashSet::from([i, j]));
        }
        _ => { /* both boxes already in the same circuit */ }
    }
}

pub fn part1(input: &str, junctions: u32) -> usize {
    let ParseInputResult(_, box_pairs) = parse_input(input);
    let mut circuits: Vec<HashSet<usize>> = vec![];

    for &(i, j, _) in box_pairs.iter().take(junctions as usize) {
        junction_boxes(i, j, &mut circuits);
    }

    circuits
        .iter()
        .map(|set| set.len())
        .sorted()
        .rev()
        .take(3)
        .product()
}

pub fn part2(input: &str) -> usize {
    let ParseInputResult(boxes, box_pairs) = parse_input(input);
    let mut circuits: Vec<HashSet<usize>> = vec![];

    for &(i, j, _) in box_pairs.iter() {
        junction_boxes(i, j, &mut circuits);

        if circuits.len() == 1 && circuits[0].len() == boxes.len() {
            return boxes[i].0 as usize * boxes[j].0 as usize;
        }
    }

    unreachable!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        162,817,812
        57,618,57
        906,360,560
        592,479,940
        352,342,300
        466,668,158
        542,29,236
        431,825,988
        739,650,466
        52,470,668
        216,146,977
        819,987,18
        117,168,530
        805,96,715
        346,949,466
        970,615,88
        941,993,340
        862,61,35
        984,92,344
        425,690,689
    "};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT, 10), 40);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt"), 1000), 79560);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 25272);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 31182420);
    }
}
