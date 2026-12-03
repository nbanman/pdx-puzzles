use advent::utilities::get_input::get_input;
use utilities::structs::{coord::Coord2, stopwatch::{ReportDuration, Stopwatch}};

type Output = usize;
type Pos = Coord2;

fn main() {
    let input = get_input(26, 3).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    println!("Input parsed ({})", stopwatch.lap().report());
    let (one, two) = solve(&input);
    println!("1. {}", one);
    println!("2. {} ({} combined)", two, stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn solve(map: &str) -> (Output, Output) {
    let width = map.as_bytes().iter().position(|i| *i == b'\n').unwrap() as i64 + 1;
    let is_tree = |pos: Pos| {
        if pos.x() < 0 || pos.y() < 0 {
            return false;
        }
        let idx = pos.y() * width + pos.x();
        idx >=0 && (idx as usize) < map.len() && map.as_bytes()[idx as usize] == b'#'
    };
    let trees: Vec<_> = map.as_bytes()
        .into_iter()
        .enumerate()
        .filter(|&(_, &b)| b == b'#')
        .map(|(idx, _)| Pos::from_index(idx, width as usize).unwrap())
        .collect();

    let mut one = 0;
    let mut two = 0;

    for (i, &first) in trees.iter().enumerate() {
        for &second in &trees[i + 1..] {
            if first.x() < second.x() {
                let orthogonal = Coord2::new([
                    -(second.y() - first.y()),
                    second.x() - first.x(),
                ]);
                let square = is_tree(first + orthogonal) && is_tree(second + orthogonal);

                if square {
                    two += 1;
                    if first.y() == second.y() {
                        one += 1;
                    }
                }
            }
        }
    }
    
    (one, two)
}

#[test]
fn default() {
    let input = get_input(26, 3).unwrap();
    let (one, two) = solve(&input);
    assert_eq!(277, one);
    assert_eq!(1103, two);
}

// Input parsed (170ns)
// 1. 277
// 2. 1103 (1.172ms combined)
// Total: 1.174ms
