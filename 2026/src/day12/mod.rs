use std::cmp::Reverse;
use std::collections::BinaryHeap;

// Sides of a room, each with a door in its middle
const UP: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

const UNREACHABLE: u64 = u64::MAX;

/// Fewest steps between the doors in the middles of a room's four sides, by side
type Doors = [[u64; 4]; 4];

struct Schematic {
    // Rooms per side of a template, and tiles per side of a mundane room
    size: usize,
    // Room type of each template cell, room by room
    templates: Vec<u8>,
    // Each room type deployed in mundane mode
    mundane: Vec<Doors>,
    // The room type the workshop is deployed from
    workshop: usize,
}

fn parse(input: &str) -> Schematic {
    let bytes = input.as_bytes();
    let header = b"Room \"T\":\n\n".len();
    let size = bytes[header..]
        .iter()
        .position(|&byte| byte == b'\n')
        .unwrap();
    let diagram = size * (size + 1);
    // Room name, and where its template and mundane diagrams start
    let mut rooms = Vec::new();
    let mut position = 0;
    while position < bytes.len() {
        let template = position + header;
        let mundane = template + diagram + 1;
        rooms.push((bytes[position + b"Room \"".len()], template, mundane));
        position = mundane + diagram + 2;
    }
    let mut types = [u8::MAX; 128];
    for (index, &(name, _, _)) in rooms.iter().enumerate() {
        types[name as usize] = index as u8;
    }
    let mut templates = Vec::with_capacity(rooms.len() * size * size);
    for &(_, template, _) in &rooms {
        for row in 0..size {
            let line = &bytes[template + row * (size + 1)..][..size];
            templates.extend(line.iter().map(|&name| types[name as usize]));
        }
    }
    let mut distances = vec![UNREACHABLE; size * size];
    let mut queue = Vec::with_capacity(size * size);
    let mundane = rooms
        .iter()
        .map(|&(_, _, mundane)| {
            let open =
                |row: usize, column: usize| bytes[mundane + row * (size + 1) + column] == b'.';
            let middle = size / 2;
            let doors = [
                middle,
                (size - 1) * size + middle,
                middle * size,
                middle * size + size - 1,
            ];
            let mut steps = [[UNREACHABLE; 4]; 4];
            for (from, &door) in doors.iter().enumerate() {
                distances.fill(UNREACHABLE);
                distances[door] = 0;
                queue.clear();
                queue.push(door);
                let mut head = 0;
                while let Some(&tile) = queue.get(head) {
                    head += 1;
                    let (row, column) = (tile / size, tile % size);
                    let neighbors = [
                        (row > 0).then(|| tile - size),
                        (row + 1 < size).then(|| tile + size),
                        (column > 0).then(|| tile - 1),
                        (column + 1 < size).then(|| tile + 1),
                    ];
                    for neighbor in neighbors.into_iter().flatten() {
                        if open(neighbor / size, neighbor % size)
                            && distances[neighbor] == UNREACHABLE
                        {
                            distances[neighbor] = distances[tile] + 1;
                            queue.push(neighbor);
                        }
                    }
                }
                for (to, &other) in doors.iter().enumerate() {
                    steps[from][to] = distances[other];
                }
            }
            steps
        })
        .collect();
    Schematic {
        size,
        templates,
        mundane,
        workshop: types[b'T' as usize] as usize,
    }
}

/// The doors of every room type deployed recursively over rooms of the level below: at any
/// level, the middle of each side is the door in the middle of the room in its middle
fn deploy_recursively(schematic: &Schematic, below: &[Doors]) -> Vec<Doors> {
    let size = schematic.size;
    let middle = size / 2;
    // Each node is a door of a room of the template: (row * size + column) * 4 + side
    let node = |row: usize, column: usize, side: usize| (row * size + column) * 4 + side;
    let outer = [
        node(0, middle, UP),
        node(size - 1, middle, DOWN),
        node(middle, 0, LEFT),
        node(middle, size - 1, RIGHT),
    ];
    let mut distances = vec![UNREACHABLE; size * size * 4];
    let mut heap = BinaryHeap::new();
    (0..below.len())
        .map(|room| {
            let template = &schematic.templates[room * size * size..][..size * size];
            let mut steps = [[UNREACHABLE; 4]; 4];
            for (from, &door) in outer.iter().enumerate() {
                distances.fill(UNREACHABLE);
                distances[door] = 0;
                heap.push(Reverse((0, door)));
                while let Some(Reverse((distance, door))) = heap.pop() {
                    if distance > distances[door] {
                        continue;
                    }
                    let (cell, side) = (door / 4, door % 4);
                    let (row, column) = (cell / size, cell % size);
                    let inside = &below[template[cell] as usize][side];
                    let mut relax = |next: usize, steps: u64| {
                        if steps != UNREACHABLE && distance + steps < distances[next] {
                            distances[next] = distance + steps;
                            heap.push(Reverse((distance + steps, next)));
                        }
                    };
                    for other in (0..4).filter(|&other| other != side) {
                        relax(cell * 4 + other, inside[other]);
                    }
                    // The facing door of the neighboring room, one step away
                    match side {
                        UP if row > 0 => relax(node(row - 1, column, DOWN), 1),
                        DOWN if row + 1 < size => relax(node(row + 1, column, UP), 1),
                        LEFT if column > 0 => relax(node(row, column - 1, RIGHT), 1),
                        RIGHT if column + 1 < size => relax(node(row, column + 1, LEFT), 1),
                        _ => {}
                    }
                }
                for (to, &other) in outer.iter().enumerate() {
                    steps[from][to] = distances[other];
                }
            }
            steps
        })
        .collect()
}

// Recursive expansions before deploying every room in mundane mode
const EXPANSIONS: usize = 8;

/// Fewest steps across the workshop, from the middle of its left side to the middle of its right
/// side: the only openings the shortest paths need at every level
pub fn part1(input: &str) -> u64 {
    let schematic = parse(input);
    // The workshop's template, then each expansion, deploys rooms of the level below
    let doors = (0..=EXPANSIONS).fold(schematic.mundane.clone(), |below, _| {
        deploy_recursively(&schematic, &below)
    });
    doors[schematic.workshop][LEFT][RIGHT]
}

pub fn part2(input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        Room \"T\":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room \"t\":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room \"9\":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room \"2\":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 19472200);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 835352787954866);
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
