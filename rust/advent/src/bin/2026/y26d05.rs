use advent::utilities::get_input::get_input;
use rustc_hash::FxHashSet;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input = Vec<Button>;
type Output = usize;

fn main() {
    let input = get_input(26, 5).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

#[derive(Copy, Clone, Debug)]
enum Button {
    Digit(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(button: &str) -> Self {
        let button = button[1..button.len() - 1].as_bytes();
        match button[0] {
            b'o' => Self::Oct,
            b'b' => Self::Bksp,
            b'*' => Self::Mul((button[1] - b'0') as usize),
            b'/' => Self::Div((button[1] - b'0') as usize),
            d => {
                if button.len() == 1 {
                    Self::Digit((d - b'0') as usize)
                } else {
                    Self::Replace((d - b'0') as usize, (button[3] - b'0') as usize)
                }
            }
        }
    }
}

impl Button {
    fn operate(&self, value: usize) -> usize {
        match *self {
            Button::Digit(d) => value * 10 + d,
            Button::Mul(d) => value * d,
            Button::Div(d) => value / d,
            Button::Replace(from, to) => Self::replace(value, from, to),
            Button::Oct => usize::from_str_radix(&format!("{value:o}"), 10).unwrap(),
            Button::Bksp => value / 10,
        }
    }

    fn replace(value: usize, from: usize, to: usize) -> usize {
        if value == 0 && from == 0 {
            to
        } else {
            let mut value = value;
            let mut replaced = 0;
            let mut place = 1;
            while value != 0 {
                let mut next = value % 10;
                if next == from {
                    next = to;
                }
                value /= 10;
                replaced += next * place;
                place *= 10;
            }
            replaced
        }
    }
}

fn parse_input(input: &str) -> Input {
    input.split(' ').map(|s| s.into()).collect()
}

fn solve(buttons: &Input, limit: Option<usize>) -> Output {
    let mut display_values: FxHashSet<usize> = FxHashSet::default();
    let mut recent_values: FxHashSet<usize> = FxHashSet::default();
    recent_values.insert(0);
    let mut pass = 0;
    loop {
        let values: Vec<usize> = recent_values.iter().copied().collect();
        display_values.extend(recent_values.drain());
        for &value in values.iter() {
            for button in buttons {
                let new_value = button.operate(value);
                if new_value < 10_000 && !display_values.contains(&new_value) {
                    recent_values.insert(new_value);
                }
            }           
        }
        pass += 1;
        if Some(pass) == limit || recent_values.is_empty() {
            break;
        }
    }
    display_values.extend(recent_values.drain());
    display_values.iter().sum()
}

fn part1(buttons: &Input) -> Output {
    solve(buttons, Some(3))
}

fn part2(buttons: &Input) -> Output {
    solve(buttons, None)
}

#[test]
fn default() {
    let input = get_input(26, 5).unwrap();
    let input = parse_input(&input);
    assert_eq!(22743, part1(&input));
    assert_eq!(42939414, part2(&input));
}

#[test]
fn test1() {
    let input = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
    let input = parse_input(input);
    assert_eq!(4268, part1(&input));
}

#[test]
fn test2() {
    let input = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
    let input = parse_input(input);
    assert_eq!(35332647, part2(&input));
}

// Input parsed (910ns)
// 1. 22743 (17μs)
// 2. 42939414 (1.026ms)
// Total: 1.047ms