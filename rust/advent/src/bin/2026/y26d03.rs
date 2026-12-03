use std::cmp::min;
use advent::utilities::get_input::get_input;
use utilities::structs::grid::Grid2;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input = Grid2<bool>;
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
    Grid2::new2d_map_str(input, |c| c == '#').unwrap()
}

fn solve<F>(map: &Input, squares: F) -> Output
where
    F: Fn(usize, usize, &mut Output, &Input)
{
    let mut count = 0;

    // algorithm will always start at the top-right
    for y in 0..=map.height() - 1 {
        for x in 0..=map.width() - 1 {
            if map[[x, y]] {
                squares(x, y, &mut count, map);
            }
        }
    }
    count
}

fn part1(map: &Input) -> Output {
    let squares = |x: usize, y: usize, count: &mut Output, map: &Input| {
        let max_dist = min(
            map.width() - 1 - x,
            map.height() - 1 - y,
        );
        for dist in 1..=max_dist {
            if map[[x + dist, y]]
                && map[[x, y + dist]]
                && map[[x + dist, y + dist]]
            {
                *count += 1;
            }
        }
    };

    solve(map, squares)
}

fn part2(map: &Input) -> Output {
    let squares = |x: usize, y: usize, count: &mut Output, map: &Input| {
        let x = x as i32;
        let y = y as i32;
        for a in 1i32..(map.width() as i32 - x) {
            let tr_x = x + a;
            if tr_x < 0 {
                continue;
            }
            for b in 0..(map.height() as i32 - y) {
                let tr_y = y + b;
                if tr_y < 0 || tr_y as usize >= map.height() {
                    continue;
                }
                if map[[tr_x as usize, tr_y as usize]] {
                    let br_x = tr_x - b;
                    if br_x < 0 || br_x as usize >= map.width() {
                        continue;
                    }
                    let br_y = tr_y + a;
                    if br_y < 0 || br_y as usize >= map.height() {
                        continue;
                    }
                    if map[[br_x as usize, br_y as usize]] {
                        let bl_x = br_x - a;
                        if bl_x < 0 || bl_x as usize >= map.width() {
                            continue;
                        }
                        let bl_y = br_y - b;
                        if bl_y < 0 || bl_y as usize >= map.height() {
                            continue;
                        }
                        if map[[bl_x as usize, bl_y as usize]] {
                            *count += 1;
                        }
                    }
                }
            }
        }
    };
    solve(map, squares)
}

#[test]
fn default() {
    let input = get_input(26, 3).unwrap();
    let input = parse_input(&input);
    assert_eq!(277, part1(&input));
    // assert_eq!(YY, part2(&input));
}

#[test]
fn test2() {
    let input: [&str; 8] = [
        r"#...#
.....
.....
.....
#...#
",
        r".#...
....#
.....
#....
...#.
",
        r"..#..
.....
#...#
.....
..#..
",
        r"....#..
.......
#......
.......
......#
.......
..#....
",
        r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        r"#.###
.##.#
##.##
.#.#.
.##.#
",
        r"#######
#######
#######
#######
#######
#######
#######
",
    ];
    let input: [Grid2<bool>; 8] = input.map(|s| parse_input(s));
    assert_eq!(1, part2(&input[0]));
    assert_eq!(1, part2(&input[1]));
    assert_eq!(1, part2(&input[2]));
    assert_eq!(1, part2(&input[3]));
    assert_eq!(6, part2(&input[4]));
    assert_eq!(6, part2(&input[5]));
    assert_eq!(5, part2(&input[6]));
    assert_eq!(196, part2(&input[7]));
}

// Input parsed (75μs)
// 1. 277 (325μs)
// 2. 1103 (24.482ms)
// Total: 24.888ms
