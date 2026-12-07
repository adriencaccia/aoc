use rustc_hash::FxHashMap;

enum Location<'a> {
    Coordinates(i32, i32),
    From(&'a [u8], (i32, i32)),
    Between(&'a [u8], &'a [u8]),
}

fn parse_number(bytes: &[u8]) -> i32 {
    let (sign, digits) = match bytes[0] {
        b'-' => (-1, &bytes[1..]),
        b'+' => (1, &bytes[1..]),
        _ => (1, bytes),
    };
    sign * digits
        .iter()
        .fold(0, |number, &digit| number * 10 + (digit - b'0') as i32)
}

fn parse_pair(bytes: &[u8]) -> (i32, i32) {
    let comma = bytes.iter().position(|&byte| byte == b',').unwrap();
    (
        parse_number(&bytes[..comma]),
        parse_number(&bytes[comma + 1..]),
    )
}

fn parse(input: &str) -> FxHashMap<&[u8], Location<'_>> {
    input
        .as_bytes()
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            let words: Vec<&[u8]> = line.split(|&byte| byte == b' ').collect();
            let location = match words[2] {
                b"at" => {
                    let (x, y) = parse_pair(words[3]);
                    Location::Coordinates(x, y)
                }
                b"between" => Location::Between(words[3], words[5]),
                offset => Location::From(words[4], parse_pair(offset)),
            };
            (words[0], location)
        })
        .collect()
}

fn resolve(locations: &FxHashMap<&[u8], Location>, name: &[u8]) -> (i32, i32) {
    match locations[name] {
        Location::Coordinates(x, y) => (x, y),
        Location::From(origin, (dx, dy)) => {
            let (x, y) = resolve(locations, origin);
            (x + dx, y + dy)
        }
        Location::Between(first, second) => {
            let (first_x, first_y) = resolve(locations, first);
            let (second_x, second_y) = resolve(locations, second);
            ((first_x + second_x) / 2, (first_y + second_y) / 2)
        }
    }
}

pub fn part1(input: &str) -> String {
    let (x, y) = resolve(&parse(input), b"SHOVEL");
    format!("{x},{y}")
}

// Solving modulo this prime keeps every step of the elimination exact
const PRIME: u64 = (1 << 61) - 1;

fn mul_mod(a: u64, b: u64) -> u64 {
    (a as u128 * b as u128 % PRIME as u128) as u64
}

fn modular(value: i64) -> u64 {
    value.rem_euclid(PRIME as i64) as u64
}

fn inverse(value: u64) -> u64 {
    let (mut result, mut base, mut exponent) = (1, value, PRIME - 2);
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mul_mod(result, base);
        }
        base = mul_mod(base, base);
        exponent >>= 1;
    }
    result
}

/// Sum of coefficient * location equals the constant, for x and for y
struct Equation {
    terms: Vec<(usize, u64)>,
    constant: [u64; 2],
}

/// Dense scratch space to add up sparse rows
struct Accumulator {
    coefficients: Vec<u64>,
    present: Vec<bool>,
    names: Vec<usize>,
}

impl Accumulator {
    fn new(size: usize) -> Self {
        Self {
            coefficients: vec![0; size],
            present: vec![false; size],
            names: Vec::new(),
        }
    }

    fn add(&mut self, name: usize, coefficient: u64) {
        if !self.present[name] {
            self.present[name] = true;
            self.names.push(name);
        }
        self.coefficients[name] = (self.coefficients[name] + coefficient) % PRIME;
    }

    /// The non-zero terms added up, leaving the accumulator empty
    fn take(&mut self) -> Vec<(usize, u64)> {
        let mut terms = Vec::with_capacity(self.names.len());
        for name in self.names.drain(..) {
            self.present[name] = false;
            let coefficient = std::mem::take(&mut self.coefficients[name]);
            if coefficient != 0 {
                terms.push((name, coefficient));
            }
        }
        terms
    }
}

fn intern<'a>(ids: &mut FxHashMap<&'a [u8], usize>, name: &'a [u8]) -> usize {
    let next = ids.len();
    *ids.entry(name).or_insert(next)
}

fn subtract_scaled(constant: &mut [u64; 2], factor: u64, other: [u64; 2]) {
    for axis in 0..2 {
        constant[axis] = (constant[axis] + PRIME - mul_mod(factor, other[axis])) % PRIME;
    }
}

/// Coordinates of `target` from all the instructions solved together as linear equations
fn solve_location(input: &str, target: &[u8]) -> (i64, i64) {
    let mut ids: FxHashMap<&[u8], usize> = FxHashMap::default();
    let mut equations = Vec::new();
    for line in input.as_bytes().split(|&byte| byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        let words: Vec<&[u8]> = line.split(|&byte| byte == b' ').collect();
        let name = intern(&mut ids, words[0]);
        equations.push(match words[2] {
            b"at" => {
                let (x, y) = parse_pair(words[3]);
                Equation {
                    terms: vec![(name, 1)],
                    constant: [modular(x as i64), modular(y as i64)],
                }
            }
            b"between" => Equation {
                terms: vec![
                    (name, 2),
                    (intern(&mut ids, words[3]), PRIME - 1),
                    (intern(&mut ids, words[5]), PRIME - 1),
                ],
                constant: [0, 0],
            },
            offset => {
                let (dx, dy) = parse_pair(offset);
                Equation {
                    terms: vec![(name, 1), (intern(&mut ids, words[4]), PRIME - 1)],
                    constant: [modular(dx as i64), modular(dy as i64)],
                }
            }
        });
    }
    let target = ids[target];

    // Reduced row echelon form, built one equation at a time: pivots[name] has coefficient 1 for
    // name and no other pivot name
    let mut pivots: Vec<Option<Equation>> = (0..ids.len()).map(|_| None).collect();
    let mut accumulator = Accumulator::new(ids.len());
    for equation in equations {
        let mut constant = equation.constant;
        for &(name, coefficient) in &equation.terms {
            match &pivots[name] {
                Some(pivot) => {
                    for &(other, pivot_coefficient) in &pivot.terms {
                        if other != name {
                            accumulator.add(other, PRIME - mul_mod(coefficient, pivot_coefficient));
                        }
                    }
                    subtract_scaled(&mut constant, coefficient, pivot.constant);
                }
                None => accumulator.add(name, coefficient),
            }
        }
        let terms = accumulator.take();
        let Some(&(pivot_name, pivot_coefficient)) = terms.first() else {
            continue;
        };
        let scale = inverse(pivot_coefficient);
        let row = Equation {
            terms: terms
                .iter()
                .map(|&(name, coefficient)| (name, mul_mod(coefficient, scale)))
                .collect(),
            constant: constant.map(|value| mul_mod(value, scale)),
        };
        for other in pivots.iter_mut().flatten() {
            let Some(position) = other.terms.iter().position(|&(name, _)| name == pivot_name)
            else {
                continue;
            };
            let factor = other.terms.swap_remove(position).1;
            for &(name, coefficient) in &other.terms {
                accumulator.add(name, coefficient);
            }
            for &(name, coefficient) in &row.terms {
                if name != pivot_name {
                    accumulator.add(name, PRIME - mul_mod(factor, coefficient));
                }
            }
            other.terms = accumulator.take();
            subtract_scaled(&mut other.constant, factor, row.constant);
        }
        pivots[pivot_name] = Some(row);
    }

    let solved = pivots[target].as_ref().unwrap();
    assert_eq!(
        solved.terms.len(),
        1,
        "the instructions do not pin down the target"
    );
    let signed = |value: u64| {
        if value > PRIME / 2 {
            value as i64 - PRIME as i64
        } else {
            value as i64
        }
    };
    (signed(solved.constant[0]), signed(solved.constant[1]))
}

pub fn part2(input: &str) -> String {
    let (x, y) = solve_location(input, b"X");
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), "10185,13797");
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), "16570,19483");
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(
            solve_location(
                "P is at 10,0\nB is +2,+0 from A\nP is between A and B\n",
                b"A"
            ),
            (9, 0)
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), "19764,17662");
    }
}
