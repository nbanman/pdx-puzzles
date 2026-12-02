use advent::utilities::get_input::get_input;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input<'a> = &'a str;
type Output = usize;

fn main() {
    let input = get_input(26, 3).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input {
    todo!()
}

fn part1(input: &Input) -> Output {
    todo!()
}

fn part2(input: &Input) -> Output {
    todo!()
}

#[test]
fn default() {
    let input = get_input(26, 3).unwrap();
    let input = parse_input(&input);
    // assert_eq!(YY, part1(&input));
    // assert_eq!(YY, part2(&input));
}

#[test]
fn test1() {
    let input = r"";
    let input = parse_input(input);
    // assert_eq!(YY, part1(&input));
}

#[test]
fn test2() {
    let input = r"";
    let input = parse_input(input);
    // assert_eq!(YY, part2(&input));
}

