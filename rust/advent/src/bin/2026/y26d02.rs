use advent::utilities::get_input::get_input;
use itertools::Itertools;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input = Vec<usize>;
type Output = usize;

fn main() {
    let input = get_input(26, 2).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input {
    input
        .as_bytes()
        .into_iter()
        .map(|b| {
            match &b {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => unreachable!(),
            }
        })
        .collect()
}

fn dist(start: usize, end: usize) -> Output {
    if end > start {
        end - start
    } else {
        6 - start + end
    }
}

fn next(start: usize, colors: &[usize; 6]) -> Option<usize> {
    let n = start + colors.len();
    (1..colors.len())
        .map(|i| (n - i) % colors.len())
        .find(|&next| colors[next] != 0)
}

fn part1(input: &Input) -> Output {
    std::iter::once(0)
        .chain(input.iter().copied())
        .tuple_windows()
        .map(|(start, end)| dist(start, end))
        .sum()
}

fn part2(input: &Input) -> Output {
    let mut colors = [0usize; 6];
    for color in input {
        colors[*color] += 1;
    }
    let mut start = 0;
    let mut distance = 6 * colors[0];
    colors[0] = 0;
    while let Some(next) = next(start, &colors) {
        distance += dist(start, next) + 6 * (colors[next].checked_sub(1).unwrap_or(0));
        colors[next] = 0;
        start = next;
    }
    distance
}

#[test]
fn default() {
    let input = get_input(26, 2).unwrap();
    let input = parse_input(&input);
    // assert_eq!(YY, part1(&input));
    // assert_eq!(YY, part2(&input));
}

#[test]
fn test1() {
    let input = r"obbvb";
    let input = parse_input(input);
    assert_eq!(16, part1(&input));
}

#[test]
fn test2() {
    let input1 = r"rybryb";
    let input1 = parse_input(input1);
    assert_eq!(32, part2(&input1));

    let input2 = r"vrvbvg";
    let input2 = parse_input(input2);
    assert_eq!(33, part2(&input2));

    let input3 = r"groovyyoyo";
    let input3 = parse_input(input3);
    assert_eq!(55, part2(&input3));

    let input4 = r"roygbvroygbvroygbv";
    let input4 = parse_input(input4);
    assert_eq!(103, part2(&input4));
}

// Input parsed (3μs)
// 1. 3645 (5μs)
// 2. 5887 (2μs)
// Total: 12μs
