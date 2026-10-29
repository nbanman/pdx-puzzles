use everybody_codes::utilities::inputs::get_event_inputs_provisional;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use utilities::{debug_print, debug_println, structs::stopwatch::{ReportDuration, Stopwatch}};

type Input<'a> = &'a str;

fn main() {
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let (input1, input2, input3) = get_event_inputs_provisional(26, 2);
    println!("Input parsed ({})", stopwatch.lap().report());
    if let Some(input1) = input1 {
        println!("1. {} ({})", part1(&input1), stopwatch.lap().report());
    }
    if let Some(input2) = input2 {
        println!("2. {} ({})", part2(&input2), stopwatch.lap().report());
    }
    if let Some(input3) = input3 {
        println!("3. {} ({})", part3(&input3), stopwatch.lap().report());
    }
    println!("Total: {}", stopwatch.stop().report());
}

fn get_comparisons(line: &str) -> Vec<Vec<usize>> {
    line.split(' ')
        .map(|comp| {
            let op_idx = comp.find(|c: char| !c.is_ascii_digit()).unwrap();
            let a = &comp[..op_idx];
            let b = &comp[op_idx + 1..];
            let sm: usize;
            let lg: usize;
            if &comp[op_idx..op_idx + 1] == "<" {
                sm = a.parse().unwrap();
                lg = b.parse().unwrap();
            } else {
                sm = b.parse().unwrap();
                lg = a.parse().unwrap();
            }
            let mut comp = Vec::new();
            comp.push(sm);
            comp.push(lg);
            comp
        })
        .collect()
}

fn part1(input: Input) -> usize {
    input
        .lines()
        .map(|line| {
            let comparisons = get_comparisons(line);
            let digits = (usize::isqrt(1 + 8 * comparisons.len()) - 1) / 2 + 1;
            let mut alloys = vec![0usize; digits];
            for mut vc in comparisons {
                alloys[vc.pop().unwrap() - 1] += 1;
            }
            alloys
                .into_iter()
                .enumerate()
                .sorted_unstable_by_key(|&(_, lg)| lg)
                .rev()
                .map(|(idx, _)| idx + 1)
                .fold(0, |acc, d| acc * 10 + d)
        })
        .sum()
}

fn part2(input: Input) -> usize {
    input
        .lines()
        .map(|line| {
            let mut comparisons = get_comparisons(line);
            let sorted = sort(&mut comparisons);
            sorted.into_iter().rev().fold(0, |acc, &n| acc * 10 + n)
        })
        .sum()
}

fn sort(comparisons: &mut Vec<Vec<usize>>) -> &Vec<usize> {
    let verbose = false;
    let blades: FxHashSet<usize> = comparisons.iter().flatten().copied().collect();
    let blade_count = blades.len();
    let mut i = 0;
    'outer: loop {
        if i >= comparisons.len() {
            i = 0;
        }
        let mut j = if i == 0 {
            1
        } else {
            0
        };
        while j < comparisons.len() {
            if i >= comparisons.len() {
                i = 0;
                if j == 0 {
                    j = 1;
                }
            }
            let a: &mut Vec<usize>;
            let b: &mut Vec<usize>;
            if i < j {
                let (left, right) = comparisons.split_at_mut(i + 1);
                a = &mut left[i];
                b = &mut right[j - i - 1];
            } else {
                let (left, right) = comparisons.split_at_mut(j + 1);
                a = &mut right[i - j - 1];
                b = &mut left[j];
            }
            debug_print!(verbose, "i: {i}, j: {j}, a: {:?}, b: {:?}", a, b);
            if a == b {
                println!(", identical!");
                comparisons.remove(j);
                continue;
            }
            if a.first() == b.last() {
                b.pop();
                b.append(a);
                debug_println!(verbose, ", add a to b: {:?}", b);
                if b.len() == blade_count {
                    return b;
                }
                comparisons.remove(i);
                continue 'outer;
            } else if b.first() == a.last() {
                a.pop();
                a.append(b);
                debug_println!(verbose, ", add b to a: {:?}", a);
                if a.len() == blade_count {
                    return a;
                }
                comparisons.remove(j);
                continue;
            }
            for idx in 0..a.len() - 1 {
                let l = a[idx];
                let r = a[idx + 1];
                if let Some(bl) = b.iter().position(|&n| n == l) 
                    && let Some(br) = b.iter().position(|&n| n == r)
                {
                    // if b is fully expanded version of a, just dump a
                    if a.len() == 2 {
                        comparisons.remove(i);
                        debug_println!(verbose, ", b subsumes a");
                        if i == comparisons.len() {
                            i = 0;
                        }
                        continue 'outer;
                    }
                    if br - bl > 1 {
                        a.splice(idx + 1..idx + 1, b[bl + 1..br].iter().copied());
                        debug_println!(verbose, ", expand a to {:?}", a);
                        if a.len() == blade_count {
                            return a;
                        }
                        if b.len() == 2 {
                            b.clear();
                        } else  {
                            if br != b.len() - 1 {
                                let c = b[br..].to_vec();
                                if bl != 0 {
                                    b.truncate(bl + 1);
                                    comparisons.push(c);
                                    continue 'outer;                                        
                                } else {
                                    *b = c;
                                }
                            } else if bl != 0 {
                                b.truncate(bl + 1);
                            }
                        }
                        continue;
                    }
                }
            }
            debug_println!(verbose, "");
            if b.is_empty() {
                comparisons.remove(j);
                if j < i {
                    i -= 1;
                }
            } else {
                j += 1;
                if i == j {
                    j += 1;
                }
            }
        }
        i = if i == comparisons.len() - 1 {
            0
        } else {
            i + 1
        };
    }
}

fn part3(input: Input) -> u64 {
    todo!()
}

#[test]
fn default() {
    // let (input1, input2, input3) =
    //        everybody_codes::utilities::inputs::get_event_inputs(26, XX);
    // assert_eq!(ZZ, part1(&input1));
    // assert_eq!(ZZ, part2(&input2));
    // assert_eq!(ZZ, part3(&input3));
}

#[test]
fn example() {
    let input1 = r"4<3 2<5 3>1 1>2 1<5 4<1 3>2 4<2 3>5 4<5
4>1 2>1 3>2 1<5 4>5 2<5 3>1 4>3 2<4 5<3
5>1 5>2 4>1 2<4 3>2 3<4 1>2 3>5 1<3 4>5";
    assert_eq!(122157, part1(input1));
    let input2 = r"2<5 3>1 1>2 1<5 4<1 3>2 4<2 3>5 4<5
2>1 3>2 1<5 4>5 2<5 3>1 4>3 2<4 5<3
5>1 5>2 4>1 3>2 3<4 1>2 3>5 1<3 4>5";
    assert_eq!(122157, part2(input2));
    let input3 = r"";
    // assert_eq!(ZZ, part3(input3));
}
