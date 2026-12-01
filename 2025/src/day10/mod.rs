use itertools::Itertools;
use microlp::{ComparisonOp, LinearExpr, Problem, Variable};

pub fn part1(input: &str) -> u32 {
    input.lines().fold(0, |acc, line| {
        let (indicator_str, buttons_str) = line.split_once(' ').unwrap();
        let mut desired_layout: [bool; 10] = [false; 10];
        for (i, c) in indicator_str[1..indicator_str.len() - 1].char_indices() {
            desired_layout[i] = c == '#';
        }

        let buttons_combs: Vec<Vec<u8>> = buttons_str
            .split(" {")
            .next()
            .unwrap()
            .split(' ')
            .map(|button_str| {
                button_str[1..button_str.len() - 1]
                    .split(',')
                    .map(|i| i.parse().unwrap())
                    .collect_vec()
            })
            .collect();

        let min_buttons = buttons_combs
            .into_iter()
            .powerset()
            .map(|buttons_comb| {
                let mut comb_layout: [bool; 10] = [false; 10];
                for i in buttons_comb.iter().flatten() {
                    comb_layout[*i as usize] = !comb_layout[*i as usize];
                }

                if desired_layout == comb_layout {
                    buttons_comb.len()
                } else {
                    0
                }
            })
            .find_or_first(|i| *i > 0)
            .unwrap();

        acc + min_buttons as u32
    })
}

pub fn part2(input: &str) -> u32 {
    input.lines().fold(0, |acc, line| {
        let (buttons_str, joltage_str) = line.rsplit_once(" ").unwrap();
        let joltage: Vec<i32> = joltage_str[1..joltage_str.len() - 1]
            .split(',')
            .map(|j| j.parse().unwrap())
            .collect();

        let buttons: Vec<Vec<usize>> = buttons_str
            .split_once(" ")
            .unwrap()
            .1
            .split(' ')
            .map(|button_str| {
                button_str[1..button_str.len() - 1]
                    .split(',')
                    .map(|i| i.parse::<usize>().unwrap())
                    .collect()
            })
            .collect();

        let mut problem = Problem::new(microlp::OptimizationDirection::Minimize);

        let vars: Vec<Variable> = buttons
            .iter()
            .map(|_| problem.add_integer_var(1.0, (0, i32::MAX)))
            .collect();

        let mut ligth_exprs: Vec<LinearExpr> =
            (0..joltage.len()).map(|_| LinearExpr::empty()).collect();

        for (b, lights) in buttons.iter().enumerate() {
            for &l in lights {
                ligth_exprs[l].add(vars[b], 1.0)
            }
        }

        for (l, expr) in ligth_exprs.into_iter().enumerate() {
            problem.add_constraint(expr, ComparisonOp::Eq, joltage[l] as f64);
        }

        let solution = problem.solve().unwrap().into_solution().unwrap();

        acc + solution.objective().round() as u32
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        [.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
        [...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
        [.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 7);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 434);
    }

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT), 33);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 15132);
    }
}
