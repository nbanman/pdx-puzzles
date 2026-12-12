// aped u/maneatingape. My brain not good anymore, or this year is too hard.

use advent::utilities::get_input::get_input;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

struct Input<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

type Output = String;

fn main() {
    let input = get_input(26, 8).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input<'_> {
    let mut s = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1);
    Input {
        seed: &(s.next().unwrap()),
        start: s.next().unwrap().parse().unwrap(),
        length: s.next().unwrap().parse().unwrap(),
    }
}

fn solve(input: &Input, offset: usize) -> Output {
    let start = input.start + offset - 1;
    let end = start + input.length;
    let size = input.seed.len();
    (start..end)
        .map(|mut i| {
            while i >= size {
                i -= size;
                let n = (1 + 8 * i).isqrt().div_ceil(2);
                let sum = n * (n - 1) / 2;
                i = 2 * (n - 1) - (i - sum);
            }
            input.seed.as_bytes()[i] as char
        })
        .collect()
}

fn part1(input: &Input) -> Output { solve(input, 0) }

fn part2(input: &Input) -> Output { solve(input, 100_000_000_000_000) }

#[test]
fn default() {
    let input = get_input(26, 8).unwrap();
    let input = parse_input(&input);
    assert_eq!("gvcnrpvcfwrngvcn".to_string(), part1(&input));
    assert_eq!("gnfwrrncvgnfrpvg".to_string(), part2(&input));
}

#[test]
fn test1() {
    let input = r"Seed: abcde
Password start: 60
Password length: 8
";
    let input = parse_input(input);
    assert_eq!("dceacbed".to_string(), part1(&input));
}

#[test]
fn test2() {
    let input = r"Seed: abcde
Password start: 60
Password length: 8
";
    let input = parse_input(input);
    assert_eq!("edebcaac".to_string(), part2(&input));
}

// Input parsed (1μs)
// 1. gvcnrpvcfwrngvcn (8μs)
// 2. gnfwrrncvgnfrpvg (4μs)
// Total: 16μs