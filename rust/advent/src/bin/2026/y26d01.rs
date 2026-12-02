use advent::utilities::get_input::get_input;
use itertools::Itertools;
use utilities::{parsing::get_numbers::ContainsNumbers, structs::stopwatch::{ReportDuration, Stopwatch}};

type Input = Vec<(Output, Output)>;
type Output = usize;

fn main() {
    let input = get_input(26, 1).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input {
    let mut ids = [0; 1000];
    for id in input.get_numbers::<usize>() {
        ids[id] += 1;
    }
    ids.into_iter()
        .enumerate()
        .filter(|&(_, n)| n > 0)
        .sorted_unstable_by_key(|&(_, n)| n)
        .collect()
}

fn solve(input: &[(Output, Output)]) -> usize {
    input.iter().fold(1, |acc, (id, _)| acc * *id)
}

fn part1(input: &Input) -> Output {
    solve(&input[input.len() - 3..])
}

fn part2(input: &Input) -> Output {
    solve(&input[..3])
}

#[test]
fn default() {
    let input = get_input(26, 1).unwrap();
    let input = parse_input(&input);
    assert_eq!(165807936, part1(&input));
    assert_eq!(302342992, part2(&input));
}

#[test]
fn test1() {
    let input = r"57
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
";
    let input = parse_input(input);
    assert_eq!(186276, part1(&input));
}

#[test]
fn test2() {
    let input = r"57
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
";
    let input = parse_input(input);
    assert_eq!(193050, part2(&input));
}

// Input parsed (22μs)
// 1. 165807936 (4μs)
// 2. 302342992 (1μs)
// Total: 32μs
