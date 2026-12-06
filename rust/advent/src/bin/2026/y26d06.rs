use advent::utilities::get_input::get_input;
use rustc_hash::FxHashMap;
use utilities::structs::coord::{Coord2, Coord2U};
use utilities::structs::grid::{Grid2, GridRotation};
use utilities::{
    parsing::get_numbers::ContainsNumbers, structs::stopwatch::{ReportDuration, Stopwatch},
};

type Input = Vec<usize>;
type Pos = Coord2;

fn main() {
    let input = get_input(26, 6).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(&input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input {
    let mut instructions: FxHashMap<usize, Vec<usize>> = FxHashMap::default();
    for instruction in input.lines() {
        let mut lights = instruction.get_numbers::<usize>();
        let id = lights.next().unwrap();
        for connection in lights {
            instructions.entry(id).or_default().push(connection);
            instructions.entry(connection).or_default().push(id);
        }
    }
    let mut wires: Vec<usize>  = vec![0; instructions.len()];
    let width = instructions.len().isqrt();
    let (&start, start_connections) = instructions.iter()
        .find(|(_, connections)| connections.len() == 2)
        .unwrap();
    wires[0] = start;
    let a = start_connections[0];
    let b = start_connections[1];
    wires[1] = a;
    wires[width] = b;
    disconnect_wires(start, a, &mut instructions);
    disconnect_wires(start, b, &mut instructions);

    for pos in 1..width {
        let pos_id = wires[pos];
        let adjacent = pos + width - 1;
        let adj_id = wires[adjacent];
        let pos_id_edges = instructions.get(&pos_id).unwrap();
        let adj_id_edegs = instructions.get(&adj_id).unwrap();
        let &common_id = pos_id_edges.iter().find(|n| adj_id_edegs.contains(n)).unwrap();
        let pos_id_remainder = pos_id_edges.iter()
            .find(|&&n| n != common_id)
            .map(|n| *n);
        wires[pos + width] = common_id;
        disconnect_wires(pos_id, common_id, &mut instructions);
        disconnect_wires(adj_id, common_id, &mut instructions);
        if let Some(pos_id_remainder) = pos_id_remainder {
            wires[pos + 1] = pos_id_remainder;
            disconnect_wires(pos_id, pos_id_remainder, &mut instructions);
        }
    }

    for pos in width..wires.len() - width {
        let pos_id = wires[pos];
        let below_id = instructions.get(&pos_id).unwrap()[0];
        wires[pos + width] = below_id;
        disconnect_wires(pos_id, below_id, &mut instructions);
        if pos % width != 0 {
            let adj_id = wires[pos + width - 1];
            disconnect_wires(below_id, adj_id, &mut instructions);
        }
    }
    wires
}

fn disconnect_wires(a: usize, b: usize, instructions: &mut FxHashMap<usize, Vec<usize>>) {
    let mut disconnect = |x: usize, y: usize| {
        let connections = instructions.get_mut(&x).unwrap();
        let idx = connections.iter().position(|&n| n == y).unwrap();
        connections.swap_remove(idx);
    };
    disconnect(a, b);
    disconnect(b, a);
}

fn part1(wires: &Input) -> usize {
    wires[wires.len() / 2]
}

fn solve(wires: &Input, id1: Pos, id2: Pos, id3: Pos, to_find: usize) -> String {
    let mut wires = Grid2::new2d(wires.clone(), wires.len().isqrt()).unwrap();

    let one_two = id2 - id1;
    let one_three = id3 - id1;

    let rotations = [
        GridRotation::None,
        GridRotation::Right,
        GridRotation::Right,
        GridRotation::Right,
        GridRotation::FlipX,
        GridRotation::Right,
        GridRotation::Right,
        GridRotation::Right,
    ];
    for rotation in rotations {
        wires = wires.rotate(rotation);
        if let Some(twenty_twenty_six) = pos_2026(&wires, id1, one_two, one_three, to_find) {
            return format!("{},{}", twenty_twenty_six.x(), twenty_twenty_six.y());
        }
    }
    unreachable!()
}

fn part2(wires: &Input) -> String {
    let id1 = Pos::new2d(47, 30);
    let id2 = Pos::new2d(29, 59);
    let id3 = Pos::new2d(56, 35);
    solve(wires, id1, id2, id3, 2026)
}

fn pos_2026(wires: &Grid2<usize>, id1: Pos, one_two: Pos, one_three: Pos, to_find: usize) -> Option<Pos> {
    let id1_idx: Pos = wires.coord_of_element(&1)?.try_into().ok()?;
    let id2_idx: Coord2U = (id1_idx + one_two).try_into().ok()?;
    let id_at_pos2 = *wires.get(id2_idx)?;
    if id_at_pos2 == 2 {
        let id3_idx: Coord2U = (id1_idx + one_three).try_into().ok()?;
        let id_at_pos3 = *wires.get(id3_idx)?;
        if id_at_pos3 == 3 {
            let offset = id1 - id1_idx;
            let twenty_twenty_six: Pos = wires.coord_of_element(&to_find)?.try_into().ok()?;
            return Some(twenty_twenty_six + offset);
        }
    }
    None
}

#[test]
fn default() {
    let input = get_input(26, 6).unwrap();
    let input = parse_input(&input);
    assert_eq!(1245, part1(&input));
    assert_eq!("39,40".to_string(), part2(&input));
}

#[test]
fn test1() {
    let input = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
    let input = parse_input(input);
    assert_eq!(6, part1(&input));
}

#[test]
fn test2() {
    let input = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
    let input = parse_input(input);
    assert_eq!("12,22", solve(
        &input,
        Pos::new2d(11, 20),
        Pos::new2d(10, 22),
        Pos::new2d(12, 20),
        7,
    ));
}

// Input parsed (411μs)
// 1. 1245 (6μs)
// 2. 39,40 (12μs)
// Total: 432μs
