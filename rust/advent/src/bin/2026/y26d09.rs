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
    deduce(&mut board);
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

fn print_board(board: &Input) {
    println!("{}", board.to_string(|t| {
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

fn deduce(board: &mut Input) {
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
                    OpenStatus::Equivocal(_, pos) => { equivocal.push(pos) },
                }
            }

            if open.len() == 2 {
                board[pos] = Tile::impute(open[0], open[1], true);
                for adj_pos in equivocal {
                    next.push(adj_pos);
                }
            } else if closed.len() == 2 {
                board[pos] = Tile::impute(closed[0], closed[1], false);
                for adj_pos in equivocal {
                    next.push(adj_pos);
                }
            }
        }
        std::mem::swap(&mut todo, &mut next);
    }
}

fn dfs(board: &mut Input, pos: Pos, dir: Cardinal, damaged_count: usize) -> bool {
    true
}

fn part1(board: &Input) -> Output {
    microseconds(&board)    
}

fn part2(mut board: Input) -> Output {
    todo!()
}

#[test]
fn default() {
    let input = get_input(26, 9).unwrap();
    let input = parse_input(&input);
    assert_eq!(7900614718, part1(&input));
    // assert_eq!(YY, part2(&input));
}

#[test]
fn test1() {
    let (input1, input2, input3) = itertools::Itertools::collect_tuple([
        r"...#..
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
    .into_iter())
    .unwrap();
    
    assert_eq!(50104, microseconds(&input2));
    assert_eq!(290521, part1(&input1));
    assert_eq!(1853455, part1(&input3));
}

#[test]
fn test2() {
    let input = r"";
    let input = parse_input(input);
    // assert_eq!(YY, part2(&input));
}
