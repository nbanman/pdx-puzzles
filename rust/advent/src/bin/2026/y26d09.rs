use std::fmt::Display;
use advent::utilities::get_input::get_input;
use itertools::Itertools;
use utilities::enums::cardinals::Cardinal;
use utilities::structs::coord::Coord2U;
use utilities::structs::grid::Grid2;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Traces = Vec<Option<((Pos, Cardinal), (Pos, Cardinal))>>;
type Board = Grid2<Tile>;
type Input = (Board, Traces);
type Output = usize;
type Pos = Coord2U;

#[derive(Copy, Clone, Debug, PartialEq)]
struct Tile(u8);

impl From<char> for Tile {
    fn from(c: char) -> Self {
        let i = match c {
            '#' => 0xf0,
            '|' => 0x3c,
            '-' => 0xc3,
            '.' => 0x00,
            'F' => 0x96,
            '7' => 0xa5,
            'L' => 0x5a,
            'J' => 0x69,
            _ => unreachable!()
        };
        Tile(i)
    }
}
impl Tile {
    fn blocked(&self) -> u8 { self.0 >> 4 }
    fn open(&self) -> u8 { self.0 & 0xf }
    fn equivocal(&self) -> u8 {
        !(self.blocked() | self.open()) & 0xf
    }
    fn resolved(&self) -> bool {
        self.blocked().count_ones() >= 2
    }
    fn set_open(&self, dir: Cardinal) -> Self {
        let bit = match dir {
            Cardinal::North => 8,
            Cardinal::East => 2,
            Cardinal::South => 4,
            Cardinal::West => 1,
        };
        Self(self.0 | bit).sync()
    }
    fn sync(&self) -> Self {
        let mut i = self.0;
        if (i & 0xf).count_ones() == 2 {
            i = i | ((!i << 4) & 0xff);
        }
        if (i >> 4).count_ones() == 2 {
            i = i | ((!i & 0xff) >> 4);
        }
        Self(i)
    }

    fn to_char(&self) -> char {
        match self.blocked() {
            0xf => '#',
            0x3 => '|',
            0xc => '-',
            0x9 => 'F',
            0xa => '7',
            0x5 => 'L',
            0x6 => 'J',
            _ => '.',
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        write!(f, "{}: B{}, O{} ({})", self.to_char(), self.blocked(), self.open(), self.0)
    }
}

fn main() {
    let input = get_input(26, 9).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let (board, traces) = parse_input(&input);
    println!("Input parsed ({})", stopwatch.lap().report());
    println!("1. {} ({})", part1(&board), stopwatch.lap().report());
    println!("2. {} ({})", part2(board, traces), stopwatch.lap().report());
    println!("Total: {}", stopwatch.stop().report());
}

fn dirs(bits: u8) -> impl Iterator<Item = Cardinal> {
    (0..4).filter_map(move |idx| {
        if bits & (1 << idx) != 0 {
            let dir = match idx {
                0 => Cardinal::West,
                1 => Cardinal::East,
                2 => Cardinal::South,
                3 => Cardinal::North,
                _ => unreachable!()
            };
            Some(dir)
        } else {
            None
        }
    })
}

fn parse_input(input: &str) -> Input {
    let mut board = Grid2::new2d_map_str(input, Tile::from).unwrap();
    let mut traces = Vec::from_fn(board.len(), |_| None);
    for (pos, &tile) in board.iter_with_coords() {
        if tile.open().count_ones() == 2 {
            update_traces(&board, &mut traces, pos, tile);
        }
    }
    deduce(&mut board, &mut traces, false);
    (board, traces)
}

fn microseconds(board: &Board) -> usize {
    board
        .iter_with_coords()
        .map(|(pos, tile)| {
            let ms = match tile.0 & 0xf {
                12 => 2,
                3 => 3,
                6 => 5,
                5 => 7,
                10 => 11,
                9 => 13,
                _ => 0,
            };
            ms * (1 + pos.y() + 1000 * pos.x())
        })
        .sum()
}

#[allow(dead_code)]
fn print_board(board: &Board) {
    println!("{}\n", board.to_string(|t| t.to_char()));
}

fn deduce(board: &mut Board, traces: &mut Traces, part2: bool) {
    let mut unresolved: Vec<_> = board.iter()
        .enumerate()
        .filter_map(|(idx, tile)| if tile.resolved() { None } else { Some(idx) })
        .collect();
    let mut changed = true;
    while !unresolved.is_empty() && changed {
        changed = false;
        let mut idx = unresolved.len() - 1;
        loop {
            let pos = board.coord_of(unresolved[idx]).unwrap();
            let tile = board[pos];
            static ADJACENT_VALUES: [(fn(&Pos) -> Option<Pos>, u8); 4] = [
                (Pos::north, 0x44),
                (Pos::south, 0x88),
                (Pos::east, 0x11),
                (Pos::west, 0x22),
            ];
            let st = ADJACENT_VALUES.iter()
                .fold(0, |acc, (moving, mask)| {
                    let adj_tile = if let Some(adj_pos) = moving(&pos) {
                        board.get(adj_pos).copied().unwrap_or(Tile(0xf0))
                    } else {
                        Tile(0xf0)
                    };
                    acc | (adj_tile.0 & *mask)
                });
            let neighbors_state = (st & 0b10101010) >> 1 | (st & 0b01010101) << 1;
            let mut updated_tile = Tile(neighbors_state | tile.0).sync();
            if updated_tile == tile && part2 {
                if tile.open().count_ones() == 1 && tile.blocked().count_ones() == 1 {
                    let dir = dirs(tile.open()).next().unwrap();
                    let adj_pos = pos.move_direction(dir, 1).unwrap();
                    let end = traces[board.index_of(adj_pos).unwrap()]
                        .map(|((a_pos, a_dir), b)| {
                            if a_pos.move_direction(a_dir, 1) == Some(pos) {
                                b
                            } else {
                                (a_pos, a_dir)
                            }
                        });
                    if let Some((end_pos, end_dir)) = end {
                        let (a, b) = dirs(tile.equivocal()).collect_tuple().unwrap();
                        if let Some(end_pos) = end_pos.move_direction(end_dir, 1) {
                            if end_pos == pos.move_direction(a, 1).unwrap() {
                                updated_tile = tile.set_open(b);
                            } else if end_pos == pos.move_direction(b, 1).unwrap() {
                                updated_tile = tile.set_open(a);
                            }
                        }
                    }
                }
            }    
            if updated_tile != tile {
                changed = true;
                board[pos] = updated_tile;
                if updated_tile.resolved() {
                    update_traces(board, traces, pos, updated_tile);
                    unresolved.swap_remove(idx);
                    if idx != unresolved.len() { continue; }
                }
            }
            if idx == 0 {
                break;
            } else {
                idx -= 1;
            }
        }
    }
}

fn update_traces(board: &Board, traces: &mut Traces, pos: Pos, tile: Tile) {
    let neighbor_trace: Vec<_> = dirs(tile.open())
        .map(|dir| {
            let adj_pos = pos.move_direction(dir, 1).unwrap();
            let idx = board.index_of(adj_pos).unwrap();
            let trace = traces[idx].map(|((a_pos, a_dir), b)| {
                if Some(pos) == a_pos.move_direction(a_dir, 1) {
                    b
                } else {
                    (a_pos, a_dir)
                }
            });
            (dir, trace)
        })
        .collect();
    let get_end = |idx: usize| {
        let (b, a) = neighbor_trace[idx];
        a.unwrap_or((pos, b))
    };
    let end = Some((get_end(0), get_end(1)));
    match neighbor_trace.iter().filter(|&(_, x)| x.is_some()).count() {
        0 => {
            traces[board.index_of(pos).unwrap()] = end;
        },
        1 => {
            let other = neighbor_trace.iter()
                .filter_map(|&(_, adj)| {
                    adj.map(|(pos, _)| pos)
                })
                .next()
                .unwrap();
            traces[board.index_of(pos).unwrap()] = end;
            traces[board.index_of(other).unwrap()] = end;
        }
        2 => {
            for other in neighbor_trace.into_iter()
                .filter_map(|(_, adj)| {
                    adj.map(|(pos, _)| pos)
                })
            {
                traces[board.index_of(other).unwrap()] = end;
            }
        }
        _ => { unreachable!(); }
    }
}

fn part1(board: &Board) -> Output {
    microseconds(&board)
}

fn part2(mut board: Board, mut traces: Traces) -> Output {
    deduce(&mut board, &mut traces, true);
    microseconds(&board)
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use advent::utilities::get_input::get_input;
    use crate::{microseconds, parse_input, part1, part2, Traces, Board};

    type Input = (Board, Traces);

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
        println!("{:?}", std::thread::current().name());
        let input = get_input(26, 9).unwrap();
        let (board, traces) = parse_input(&input);
        assert_eq!(7900614718, part1(&board));
        assert_eq!(8724107804, part2(board, traces));
    }

    #[test]
    fn test1() {
        assert_eq!(50104, microseconds(&INPUT[1].0));
        assert_eq!(290521, part1(&INPUT[0].0));
        assert_eq!(1853455, part1(&INPUT[2].0));
    }

    #[test]
    fn test2() {
        let (board, traces) = INPUT[0].clone();
        assert_eq!(662985, part2(board, traces));
        let (board, traces) = INPUT[2].clone();
        assert_eq!(2663193, part2(board, traces));
    }
}

// Input parsed (9.101ms)
// 1. 7900614718 (387μs)
// 2. 8724107804 (1.417ms)
// Total: 10.908ms
