use advent::utilities::get_input::get_input;
use utilities::enums::cardinals::Cardinal;
use utilities::structs::coord::Coord2U;
use utilities::structs::grid::Grid2;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input = Grid2<Tile>;
type Output = usize;
type Pos = Coord2U;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Tile {
    Obstruction,
    Damaged,
    Vt,
    Hz,
    Se,
    Sw,
    Ne,
    Nw,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vt,
            '-' => Tile::Hz,
            'F' => Tile::Se,
            '7' => Tile::Sw,
            'L' => Tile::Ne,
            'J' => Tile::Nw,
            _ => unreachable!("Unknown tile: {}", c),
        }
    }
}

impl Tile {
    fn ms(&self) -> usize {
        match self {
            Tile::Vt => 2,
            Tile::Hz => 3,
            Tile::Se => 5,
            Tile::Sw => 7,
            Tile::Ne => 11,
            Tile::Nw => 13,
            _ => 0,
        }
    }

    fn open_to(&self, dir: Cardinal, pos: Pos) -> OpenStatus {
        match self {
            Tile::Obstruction => OpenStatus::Closed(dir),
            Tile::Damaged => OpenStatus::Equivocal(dir, pos),
            Tile::Vt => match dir {
                Cardinal::North | Cardinal::South => OpenStatus::Open(dir),
                Cardinal::East | Cardinal::West => OpenStatus::Closed(dir),
            },
            Tile::Hz => match dir {
                Cardinal::East | Cardinal::West => OpenStatus::Open(dir),
                Cardinal::North | Cardinal::South => OpenStatus::Closed(dir),
            },
            Tile::Se => match dir {
                Cardinal::North | Cardinal::West => OpenStatus::Open(dir),
                _ => OpenStatus::Closed(dir),
            },
            Tile::Sw => match dir {
                Cardinal::North | Cardinal::East => OpenStatus::Open(dir),
                _ => OpenStatus::Closed(dir),
            },
            Tile::Ne => match dir {
                Cardinal::South | Cardinal::West => OpenStatus::Open(dir),
                _ => OpenStatus::Closed(dir),
            },
            Tile::Nw => match dir {
                Cardinal::South | Cardinal::East => OpenStatus::Open(dir),
                _ => OpenStatus::Closed(dir),
            },
        }
    }

    fn impute(a: Cardinal, b: Cardinal, is_open: bool) -> Self {
        let mut combo = 0u8;
        let mut set = |dir: Cardinal| {
            combo += match dir {
                Cardinal::North => 1,
                Cardinal::East => 2,
                Cardinal::South => 4,
                Cardinal::West => 8,
            }
        };
        set(a);
        set(b);

        if is_open {
            match combo {
                3 => Self::Ne,
                5 => Self::Vt,
                9 => Self::Nw,
                6 => Self::Se,
                10 => Self::Hz,
                12 => Self::Sw,
                _ => unreachable!()
            }
        } else {
            match combo {
                3 => Self::Sw,
                5 => Self::Hz,
                9 => Self::Se,
                6 => Self::Nw,
                10 => Self::Vt,
                12 => Self::Ne,
                _ => unreachable!()
            }
        }
    }

    fn trace(&self, dir: Cardinal) -> Cardinal {
        match self {
            Tile::Vt | Tile:: Hz => dir,
            Tile::Se => if dir == Cardinal::North {
                Cardinal::East
            } else {
                Cardinal::South
            },
            Tile::Sw => if dir == Cardinal::North {
                Cardinal::West
            } else {
                Cardinal::South
            },
            Tile::Ne => if dir == Cardinal::South {
                Cardinal::East
            } else {
                Cardinal::North
            },
            Tile::Nw => if dir == Cardinal::South {
                Cardinal::West
            } else {
                Cardinal::North
            },
            _ => unreachable!(),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum OpenStatus {
    Open(Cardinal),
    Closed(Cardinal),
    Equivocal(Cardinal, Pos),
}

fn main() {
    let input = get_input(26, 9).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let input = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&input), stopwatch.lap().report());
    println!("2. {} ({})", part2(input), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn parse_input(input: &str) -> Input {
    let mut board = Grid2::new2d_map_str(input, Tile::from).unwrap();
    deduce(&mut board, false);
    board
}

fn microseconds(board: &Input) -> usize {
    board
        .iter_with_coords()
        .map(|(pos, tile)| {
            tile.ms() * position_factor(pos)
        })
        .sum()
}

#[inline]
fn position_factor(pos: Pos) -> usize {
    1 + 1 * pos.y() + 1000 * pos.x()
}

#[allow(dead_code)]
fn print_board(board: &Input) {
    println!("{}\n", board.to_string(|t| {
        match t {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vt => '|',
            Tile::Hz => '-',
            Tile::Se => 'F',
            Tile::Sw => '7',
            Tile::Ne => 'L',
            Tile::Nw => 'J',
        }
    }));
}

fn deduce(board: &mut Input, part2: bool) {
    let mut todo: Vec<Pos> = board
        .iter_with_coords()
        .filter(|&(_, &tile)| tile == Tile::Damaged)
        .map(|(pos, _)| pos)
        .collect();
    let mut next: Vec<Pos> = Vec::with_capacity(todo.len());

    while !todo.is_empty() {
        for pos in todo.drain(..) {
            // first check if piece is still unassigned
            if board[pos] != Tile::Damaged { continue; }

            let neighbors = Cardinal::entries()
                .map(|dir| {
                    pos.move_direction(dir, 1)
                        .map(|adj_pos| {
                           board.get(adj_pos).map(|tile| tile.open_to(dir, adj_pos))
                        })
                        .flatten()
                        .unwrap_or(OpenStatus::Closed(dir))
                });
            let mut open = Vec::new();
            let mut closed = Vec::new();
            let mut equivocal = Vec::new();

            for adj in neighbors {
                match adj {
                    OpenStatus::Open(dir) => { open.push(dir) },
                    OpenStatus::Closed(dir) => { closed.push(dir) },
                    OpenStatus::Equivocal(dir, pos) => { equivocal.push((dir, pos)) },
                }
            }

            if open.len() == 2 {
                board[pos] = Tile::impute(open[0], open[1], true);
                for (_, adj_pos) in equivocal {
                    next.push(adj_pos);
                }
            } else if closed.len() == 2 {
                board[pos] = Tile::impute(closed[0], closed[1], false);
                for (_, adj_pos) in equivocal {
                    next.push(adj_pos);
                }
            } else if part2 && open.len() == 1 && equivocal.len() == 2 {
                for (index, (adj_dir, adj_pos)) in equivocal.iter().enumerate() {
                    const TURNS: [fn(&Cardinal) -> Cardinal; 3] =
                        [Cardinal::left, Cardinal::right, Cardinal::straight];
                    let connectors: Vec<_> = TURNS
                        .into_iter()
                        .filter_map(|turn| {
                            let dir = turn(&adj_dir);
                            let next_pos = adj_pos.move_direction(dir, 1)?;
                            let tile = *board.get(next_pos)?;
                            if tile == Tile::Obstruction || tile == Tile::Damaged { return None; }
                            let open_status = tile.open_to(dir, next_pos);
                            if matches!(open_status, OpenStatus::Closed(_)) { return None; }
                            Some((next_pos, dir, tile))
                        })
                        .collect();
                    if connectors.len() == 1 {
                        let (conn_pos, conn_dir, _) = connectors[0];
                        if let Some((p, _)) = travel_trace(board, conn_pos, conn_dir, None) {
                            if pos == p {
                                let rev_index = if index == 0 { 1 } else { 0 };
                                board[pos] = Tile::impute(open[0], equivocal[rev_index].0, true);
                                for (_, adj_pos) in equivocal {
                                    next.push(adj_pos);
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
        std::mem::swap(&mut todo, &mut next);
    }
}
fn part1(board: &Input) -> Output {
    microseconds(&board)    
}

fn travel_trace(board: &Input, pos: Pos, dir: Cardinal, initial_pos: Option<Pos>) -> Option<(Pos, Cardinal)> {
    if let Some(initial) = initial_pos && initial == pos {
        return None;
    }
    let initial_pos = if initial_pos.is_some() {
        initial_pos
    } else {
        Some(pos)
    };
    let tile = board[pos];
    if tile == Tile::Damaged {
        return Some((pos, dir));
    }
    let turn = tile.trace(dir);
    let next_pos = pos.move_direction(turn, 1)?;
    
    travel_trace(board, next_pos, turn, initial_pos)
}

fn part2(mut board: Input) -> Output {
    while board.iter().any(|&t| t == Tile::Damaged) {
        deduce(&mut board, true);
    }
    microseconds(&board)
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use advent::utilities::get_input::get_input;
    use utilities::structs::grid::Grid2;
    use crate::{Tile, microseconds, parse_input, part1, part2};

    type Input = Grid2<Tile>;

    static INPUT: LazyLock<[Input; 3]> = LazyLock::new(|| {
            [r"...#..
......
F...F.
L..7..
......
...#..
",
            r"F-7
|#|
L-J
",
            r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
        ]
        .map(|s| parse_input(s))
    });

    #[test]
    fn default() {
        let input = get_input(26, 9).unwrap();
        let input = parse_input(&input);
        assert_eq!(7900614718, part1(&input));
        assert_eq!(8724107804, part2(input));
    }

    #[test]
    fn test1() {
        assert_eq!(50104, microseconds(&INPUT[1]));
        assert_eq!(290521, part1(&INPUT[0]));
        assert_eq!(1853455, part1(&INPUT[2]));
    }

    #[test]
    fn test2() {
        assert_eq!(662985, part2(INPUT[0].clone()));
        assert_eq!(2663193, part2(INPUT[2].clone()));
    }
}

// Input parsed (4.608ms)
// 1. 7900614718 (466μs)
// 2. 8724107804 (13.407ms)
// Total: 18.486ms