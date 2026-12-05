use advent::utilities::get_input::get_input;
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
            Button::Oct => Self::octal(value),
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

    fn octal(value: usize) -> usize {
        let mut value = value;
        let mut octal = 0;
        let mut place = 1;
        while value != 0 {
            octal += place * (value % 8);
            place *= 10;
            value /= 8;
        }
        octal
    }
}

fn parse_input(input: &str) -> Input {
    input.split(' ').map(|s| s.into()).collect()
}

fn solve(buttons: &Input, limit: Option<usize>) -> Output {
    // track previous values with a boolean array for max speed
    let mut visited = [false; 10_000];
    visited[0] = true;

    // An old maneatingape trick for doing bfs while tracking depth:
    // make two vecs, drain one while putting new values in the other.
    // When exhausted, swap the two vecs, and start over. That allows you
    // to do conditional breaks at each depth threshold. In this case,
    // part 1 only allows three button presses, so we need to abort after
    // that.
    let mut next: Vec<usize> = Vec::with_capacity(3000);
    let mut todo: Vec<usize> = Vec::with_capacity(3000);
    todo.push(0);
    let mut depth = 0;
    while Some(depth) != limit && !todo.is_empty() {
        for value in todo.drain(..) {
            for button in buttons {
                let new_value = button.operate(value);
                if new_value < 10_000 && !visited[new_value] {
                    visited[new_value] = true;
                    next.push(new_value);
                }
            }
        }
        depth += 1;
        std::mem::swap(&mut next, &mut todo);
    }
    visited.iter().enumerate().filter(|&(_, &on)| on).map(|(i, _)| i).sum()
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

// Input parsed (780ns)
// 1. 22743 (17μs)
// 2. 42939414 (245μs)
// Total: 265μs
