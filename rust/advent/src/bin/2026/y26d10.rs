use rayon::iter::ParallelIterator;
use advent::utilities::get_input::get_input;
use rustc_hash::FxHashSet;
use utilities::enums::cardinals::Cardinal;
use utilities::structs::min_heap::MinHeap;
use std::collections::{VecDeque};
use rayon::iter::IntoParallelRefIterator;
use utilities::structs::str_grid::StrGrid;
use utilities::structs::{grid::Grid2, stopwatch::{ReportDuration, Stopwatch}};

type Input = Vec<Region>;
type Output = usize;

type Region = (Vec<usize>, Grid2<Option<usize>>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Vertex {
    robots: u128,
    h: usize,
    w: usize,
    f: usize,
}

impl Ord for Vertex {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl PartialOrd for Vertex {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.f.partial_cmp(&other.f) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.w.partial_cmp(&other.w)
    }
}

fn main() {
    let input = get_input(26, 10).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input {
    input.split("\n\n")
        .map(|stanza| {
            let region = StrGrid::new(stanza).unwrap();
            let mut costs = Grid2::new2d(vec![None; region.len()], region.width).unwrap();
            let find = |b: u8| {
                region.s.iter().enumerate()
                    .filter(|&(_, &r)| r == b)
                    .map(|(idx, _)| idx)
                    .collect::<Vec<usize>>()
            };
            let starts = find(b'@');
            let ends = find(b'S');
            let mut todo = VecDeque::new();

            for &end in ends.iter() {
                costs[end] = Some(0);
                todo.push_back((end, 0));
            }

            while let Some((idx, steps)) = todo.pop_front() {
                for adj in region.adjacent(idx) {
                    if adj.b != b'#' && costs[adj.pos] == None {
                        costs[adj.pos] = Some(steps + 1);
                        todo.push_back((adj.pos, steps + 1));
                    }
                }
            }
            (starts, costs)
        })
        .collect()
}

fn part1(input: &Input) -> Output {
    input.iter()
        .map(|(starts, costs)| {
            starts.iter()
                .map(|&start| costs[start].unwrap())
                .sum::<Output>()
        })
        .product()
}

fn part2(input: &Input) -> Output {
    input.par_iter().map(|region| a_star(region)).product()
}

fn a_star(region: &Region) -> Output {
    let (robots, costs) = region;

    let bits = (usize::BITS - costs.len().leading_zeros()) as usize;
    let num_robots = robots.len();
    let robots = pack_robots(robots.iter().copied(), bits);

    // checks costs to goal of each robot and selects the furthest cost
    let get_h = |robots: u128| {
        unpack_robots(robots, num_robots, bits).map(|robot| costs[robot].unwrap()).max().unwrap()
    };

    let move_robots = |robots: u128, dir: Cardinal| {
        unpack_robots(robots, num_robots, bits)
            .map(|robot| {
                costs.single_adjacent(robot, dir.into())
                    .map(|adj| {
                        if adj.value.is_some() {
                            adj.index
                        } else {
                            robot
                        }
                    })
                    .unwrap_or(robot)
            })
            .enumerate()
            .fold(0, |acc, (place, robot)| {
                acc + ((robot as u128) << (bits * place))
            })
    };
    let mut todo: MinHeap<Vertex> = MinHeap::new();
    let mut closed = FxHashSet::default();
    let h = get_h(robots);
    todo.push(Vertex { robots, h, w: 0, f: h });
    closed.insert(robots.clone());
    while let Some(Vertex { robots, h, w, f }) = todo.pop() {
        if h == 0 { return f; }
        for moved in Cardinal::entries().map(|dir| move_robots(robots, dir.into())) {
            if closed.contains(&moved) { continue; }
            closed.insert(moved.clone());
            let h = get_h(moved);
            let adj = Vertex {
                robots: moved,
                h,
                w: w + 1,
                f: w + 1 + h,
            };
            todo.push(adj);
        }
    }
    unreachable!()
}

fn pack_robots(robots: impl Iterator<Item = usize>, bits: usize) -> u128 {
    robots.enumerate().fold(0, |acc, (place, robot)| {
        acc + ((robot as u128) << (bits * place))
    })
}

fn unpack_robots(robots: u128, num_robots: usize, bits: usize) -> impl Iterator<Item = usize> {
    (0..num_robots).map(move |place| {
        ((robots >> (bits * place)) & ((1 << bits) - 1)) as usize
    })
}
#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use advent::utilities::get_input::get_input;
    use crate::{Input, parse_input, part1, part2};
        static EXAMPLE: &str = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

        static INPUT: LazyLock<Input> = LazyLock::new(|| parse_input(EXAMPLE));
        
    #[test]
    fn default() {
        let input = get_input(26, 10).unwrap();
        let input = parse_input(&input);
        assert_eq!(56958648320, part1(&input));
        assert_eq!(1061886400, part2(&input));
    }
    
    #[test]
    fn test1() {
        assert_eq!(48384, part1(&INPUT));
    }
    
    #[test]
    fn test2() {
        assert_eq!(21 * 16 * 34, part2(&INPUT));
    }
}

// Input parsed (130μs)
// 1. 56958648320 (7μs)
// 2. 1061886400 (121.998ms)
// Total: 122.146ms