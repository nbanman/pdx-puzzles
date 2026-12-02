use advent::utilities::get_input::get_input;
use itertools::Itertools;
use utilities::{parsing::get_numbers::ContainsNumbers, structs::stopwatch::{ReportDuration, Stopwatch}};

type Input = Vec<Output>;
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
        .filter(|&(_id, count)| count > 0)
        .sorted_unstable_by_key(|&(_id, count)| count)
        .map(|(id, _count)| id)
        .collect()
}

fn part1(input: &Input) -> Output {
    input[input.len() - 3..].iter().product()
}

fn part2(input: &Input) -> Output {
    input[..3].iter().product()
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use advent::utilities::get_input::get_input;
    use crate::{parse_input, part1, part2};

    #[test]
    fn default() {
        let input = get_input(26, 1).unwrap();
        let input = parse_input(&input);
        assert_eq!(165807936, part1(&input));
        assert_eq!(302342992, part2(&input));
    }

    static EXAMPLE: &str = r"57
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

    static INPUT: LazyLock<Vec<usize>> = LazyLock::new(|| parse_input(&EXAMPLE));

    #[test]
    fn test1() {
        assert_eq!(186276, part1(&INPUT));
    }

    #[test]
    fn test2() {
        assert_eq!(193050, part2(&INPUT));
    }
}
// Input parsed (22μs)
// 1. 165807936 (4μs)
// 2. 302342992 (1μs)
// Total: 32μs
