use advent::utilities::get_input::get_input;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input<'a> = &'a str;
type Output = usize;

fn main() {
    let input = get_input(26, 4).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn min_instructions(barcode: Input) -> usize {
    let barcode = barcode.as_bytes();
    (1..barcode.len()).find(|&instruction_length| {
        for column in 0..instruction_length {
            let mut first_color: Option<u8> = None;
            for &color in barcode[column..].iter().step_by(instruction_length) {
                if color != b'?' { // ignore '?'s.
                    if first_color == None {
                        // if first_color is unset, set it!
                        first_color = Some(color);
                    } else if first_color != Some(color) {
                        return false;
                    }
                }
            }
        }
        true
    })
    .unwrap_or(barcode.len())
}

fn part1(input: Input) -> Output {
    input.lines().map(|barcode| min_instructions(barcode)).sum()
}

fn part2(input: Input) -> Output {
    min_instructions(&input.replace("\n", ""))
}

#[test]
fn default() {
    let input = get_input(26, 4).unwrap();
    assert_eq!(8027, part1(&input));
    assert_eq!(1696, part2(&input));
}

#[test]
fn test1() {
    let input = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
    assert_eq!(16, part1(input));
}

#[test]
fn test2() {
    let input = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
    assert_eq!(16, part2(input));
}

// 1. 8027 (128μs)
// 2. 1696 (129μs)
// Total: 260μs
