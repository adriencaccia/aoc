use std::collections::HashMap;

use itertools::Itertools;

pub fn part1(input: &str) -> u32 {
    let mut graph: HashMap<_, _> = HashMap::new();
    input.lines().for_each(|line| {
        let (device, outputs_str) = line.split_once(": ").unwrap();
        graph.insert(device, outputs_str.split(" ").collect_vec());
    });

    fn bfs(graph: &HashMap<&str, Vec<&str>>, start: &str) -> u32 {
        if start == "out" {
            1
        } else {
            graph
                .get(start)
                .unwrap()
                .iter()
                .map(|d| bfs(graph, d))
                .sum()
        }
    }

    bfs(&graph, "you")
}

pub fn part2(input: &str) -> u64 {
    let mut graph: HashMap<_, _> = HashMap::new();
    input.lines().for_each(|line| {
        let (device, outputs_str) = line.split_once(": ").unwrap();
        graph.insert(device, outputs_str.split(" ").collect_vec());
    });
    let mut paths_cache: HashMap<_, _> = HashMap::new();

    fn bfs<'a>(
        graph: &HashMap<&str, Vec<&'a str>>,
        start: &'a str,
        end: &str,
        dac_found: bool,
        fft_found: bool,
        paths_cache: &mut HashMap<(&'a str, bool, bool), u64>,
    ) -> u64 {
        if let Some(paths) = paths_cache.get(&(start, dac_found, fft_found)) {
            return *paths;
        }
        if start == end || start == "out" {
            if dac_found && fft_found { 1 } else { 0 }
        } else {
            let mut new_dac_found = dac_found;
            if start == "dac" {
                new_dac_found = true
            }
            let mut new_fft_found = fft_found;
            if start == "fft" {
                new_fft_found = true
            }
            let paths = graph
                .get(start)
                .unwrap()
                .iter()
                .map(|d| bfs(graph, d, end, new_dac_found, new_fft_found, paths_cache))
                .sum();
            paths_cache.insert((start, new_dac_found, new_fft_found), paths);
            paths
        }
    }

    bfs(&graph, "svr", "out", false, false, &mut paths_cache)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE_INPUT: &str = indoc! {"
        aaa: you hhh
        you: bbb ccc
        bbb: ddd eee
        ccc: ddd eee fff
        ddd: ggg
        eee: out
        fff: out
        ggg: out
        hhh: ccc fff iii
        iii: out
    "};

    #[test]
    fn test_example_part1() {
        assert_eq!(part1(EXAMPLE_INPUT), 5);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("input.txt")), 431);
    }

    const EXAMPLE_INPUT_PART2: &str = indoc! {"
        svr: aaa bbb
        aaa: fft
        fft: ccc
        bbb: tty
        tty: ccc
        ccc: ddd eee
        ddd: hub
        hub: fff
        eee: dac
        dac: fff
        fff: ggg hhh
        ggg: out
        hhh: out
    "};

    #[test]
    fn test_example_part2() {
        assert_eq!(part2(EXAMPLE_INPUT_PART2), 2);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(include_str!("input.txt")), 358458157650450);
    }
}
