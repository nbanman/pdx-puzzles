#![feature(cmp_minmax)]

use std::cmp::{min_by_key, minmax_by_key};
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
    let verbose = true;
    let blades: FxHashSet<usize> = comparisons.iter().flatten().copied().collect();
    let blade_count = blades.len();
    let mut i = 0;
    'outer: loop {
        if i >= comparisons.len() - 1 {
            i = 0;
        }
        let mut j = i + 1;

        while j < comparisons.len() {
            let (left, right) = comparisons.split_at_mut(i + 1);
            let a: &mut Vec<usize> = &mut left[i];
            let b = &mut right[j - i - 1];
            debug_print!(verbose, "i: {i}, j: {j}, a: {:?}, b: {:?}", a, b);

            if a.len() >= b.len() {
                if b.iter().all(|n| a.contains(n)) {
                    debug_println!(verbose, ", b subsumed by a; deleted");
                    comparisons.remove(j);
                    continue;
                }
            } else {
                if a.iter().all(|n| b.contains(n)) {
                    if a.len() == b.len() {
                        debug_println!(verbose, ", b subsumed by a; deleted");
                        comparisons.remove(j);
                        continue;
                    }
                    debug_println!(verbose, ", a subsumed by b; deleted");
                    comparisons.remove(i);
                    continue 'outer;
                }
            }

            // see if b contains a's first, and if so, prepend anything earlier to a
            let a_front = a[0];
            if let Some(idx) = b.iter().position(|&n| n == a_front)
                && idx != 0
            {
                debug_print!(verbose, ", prepend b to a: {:?}", b);
                a.splice(0..0, b[..idx].iter().copied());
                if a.len() == blade_count {
                    return a;
                }
                if b.iter().all(|n| a.contains(n)) {
                    debug_println!(verbose, ", b subsumed by a; deleted");
                    comparisons.remove(j);
                    continue;
                }
            }
            // see if b contains a's last, and if so, append anything later to a
            let a_back = *a.last().unwrap();
            if let Some(idx) = b.iter().position(|&n| n == a_back)
                && idx != b.len() - 1
            {
                debug_print!(verbose, ", append b to a: {:?}", b);
                a.extend(b[idx + 1..].iter().copied());
                if a.len() == blade_count {
                    return a;
                }
                if a.iter().all(|n| b.contains(n)) {
                    if a.len() == b.len() {
                        debug_println!(verbose, ", b subsumed by a; deleted");
                        comparisons.remove(j);
                        continue;
                    }
                    debug_println!(verbose, ", a subsumed by b; deleted");
                    comparisons.remove(i);
                    continue 'outer;
                }
            }

            // see if a contains b's first, and if so, prepend anything earlier to b
            let b_front = b[0];
            if let Some(idx) = a.iter().position(|&n| n == b_front)
                && idx != 0
            {
                debug_print!(verbose, ", prepend a to b: {:?}", a);
                b.splice(0..0, a[..idx].iter().copied());
                if b.len() == blade_count {
                    return b;
                }
                if a.iter().all(|n| b.contains(n)) {
                    debug_println!(verbose, ", a subsumed by b; deleted");
                    comparisons.remove(i);
                    continue 'outer;
                }
            }
            // see if a contains b's last, and if so, append anything later to b
            let b_back = *b.last().unwrap();
            if let Some(idx) = a.iter().position(|&n| n == b_back)
                && idx != a.len() - 1
            {
                debug_print!(verbose, ", append a to b: {:?}", a);
                b.extend(a[idx + 1..].iter().copied());
                if b.len() == blade_count {
                    return b;
                }
                if b.iter().all(|n| a.contains(n)) {
                    debug_println!(verbose, ", b subsumed by a; deleted");
                    comparisons.remove(j);
                    continue;
                }
            }
            j += 1;
            debug_println!(verbose, "");
        }
        i += 1;
        if i == comparisons.len() {
            i = 0;
        }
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
