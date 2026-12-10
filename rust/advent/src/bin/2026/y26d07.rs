use std::array::from_fn;
use std::collections::HashMap;
use std::iter::successors;
use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap};
use advent::utilities::get_input::get_input;
use utilities::math::formulae::gcd;
use utilities::structs::stopwatch::{ReportDuration, Stopwatch};

type Input = (String, String);
const T: usize = 0;
const U: usize = 1;
const SHOVEL: usize = 2;
const X: usize = 3;

#[derive(Clone, Copy, Debug, Default)]
struct Bitset {
    bits: [u64; 16],
}

impl Bitset {
    fn set(&mut self, offset: usize, bit: bool) {
        // find the right u64 of the 16 available
        let word = &mut self.bits[offset / 64];
        // mask that isolates the one bit we want to modify
        let mask = 1 << (offset % 64);

        // if we want to make true, use or, if we want to make false, use !and
        if bit { *word |= mask; } else { *word &= !mask; }
    }

    fn union(self, other: Self) -> Self {
        Self {
            // for each word in both bitsets, perform bit_or operation, combining them
            bits: from_fn(|i| self.bits[i] | other.bits[i]),
        }
    }

    fn indices_of_set_bits(self) -> impl Iterator<Item = usize> {
        self.bits.into_iter().enumerate()
            .flat_map(|(word_index, word)| {
                successors(Some(word), |w| Some(w >> 1))
                    .take_while(|&word| word != 0)
                    .enumerate()
                    .filter(|(_, word)| word & 1 == 1)
                    .map(move |(col, _)| word_index * 64 + col)
            })
    }
}

fn main() {
    let input = get_input(26, 7).unwrap();
    let mut stopwatch = Stopwatch::new();
    stopwatch.start();
    let (shovel, x) = solve(&input);
    println!("Input solved ({})", stopwatch.lap().report());
    println!("1. {}", shovel);
    println!("2. {}", x);
    println!("Total: {}", stopwatch.stop().report());
}

fn solve(input: &str) -> Input {
    let mut tokens = Vec::new();
    // make my own indices
    let mut my_indices: FxHashMap<&str, usize> = ["t", "u", "SHOVEL", "X"]
        .into_iter()
        .chain(input
            .split([' ', '\n'])
            .filter(|s| *s != "SHOVEL" && *s != "X")
            .filter(|s| s.as_bytes().iter().all(|b| b.is_ascii_uppercase()))
            .unique())
        .enumerate()
        .map(|(v, k)| (k, v))
        .collect();

    let my_width = my_indices.len();
    let my_height = input.lines().count();

    // indexes for the equations matrix
    let mut my_cols_to_rows = vec![Bitset::default(); my_width];
    let mut my_rows_to_cols = vec![Bitset::default(); my_height];

    let mut my_equations = vec![vec![0; my_width]; my_height];

    for (row, line) in input.lines().enumerate() {
        tokens.clear();
        tokens.extend(line.split([' ', ',']));

        let mut populate = |col: usize, value: i32| {
            my_cols_to_rows[col].set(row, true);
            my_rows_to_cols[row].set(col, true);
            my_equations[row][col] = value;
        };

        match tokens[..] {
            [x, "is", "at", t, u] => {
                populate(T, t.parse().unwrap());
                populate(U, u.parse().unwrap());
                populate(my_indices[x], 1);
            },
            [y, "is", t, u, "from", x] => {
                populate(T, t.parse().unwrap());
                populate(U, u.parse().unwrap());
                populate(my_indices[x], -1);
                populate(my_indices[y], 1);
            }
            [z, "is", "between", x, "and", y] => {
                populate(my_indices[x], -1);
                populate(my_indices[y], -1);
                populate(my_indices[z], 2);
            }
            _ => unreachable!()
        }
    }

    // translate strings to usize
    let mut indices: HashMap<&str, usize, _> =
        FxHashMap::with_capacity_and_hasher(1000, FxBuildHasher::default());
    indices.extend([("t", T), ("u", U), ("SHOVEL", SHOVEL), ("X", X)]);

    let mut index = |id| {
        let size = indices.len();
        *(indices).entry(id).or_insert(size)
    };



    // intermediate parse of rows. Can't immediately create matrix because we need the metadata
    // from processing each row
    let compact: Vec<_> = input
        .lines()
        .map(|line| {
            tokens.clear();
            tokens.extend(line.split([' ', ',']));
            match tokens[..] {
                [x, "is", "at", t, u] => {
                    [
                        Some((T, t.parse().unwrap())),
                        Some((U, u.parse().unwrap())),
                        Some((index(x), 1)),
                        None,
                    ]
                },
                [y, "is", t, u, "from", x] => {
                    [
                        Some((T, t.parse().unwrap())),
                        Some((U, u.parse().unwrap())),
                        Some((index(x), -1)),
                        Some((index(y), 1)),
                    ]
                }
                [z, "is", "between", x, "and", y] => {
                    [
                        Some((index(x), -1)),
                        Some((index(y), -1)),
                        Some((index(z), 2)),
                        None,
                    ]
                }
                _ => unreachable!()
            }
        })
        .collect();

    // width and height of matrix. Width calculated by the number of unique variable names, plus
    // the T and U columns.
    let width = indices.len();
    let height = compact.len();

    // indexes for the equations matrix
    let mut cols_to_rows = vec![Bitset::default(); width];
    let mut rows_to_cols = vec![Bitset::default(); height];

    let mut equations = vec![vec![0; width]; height];

    // now, build the matrix
    for (row, terms) in compact.into_iter().enumerate() {
        for (col, value) in terms.into_iter().flatten() {
            cols_to_rows[col].set(row, true);
            rows_to_cols[row].set(col, true);
            equations[row][col] = value;
        }
    }

    // maintain list of equations that have not yet been used to eliminate variables
    let mut todo = vec![true; height];

    // track rows that will be used to give answers for SHOVEL and X
    let mut shovel_row = height;
    let mut x_row = height;

    for pivot_col in 2..width {
        // find the first row that contains a variable in that column and that hasn't been used
        let Some(pivot_row) = cols_to_rows[pivot_col]
            .indices_of_set_bits()
            .find(|&row| todo[row])
            else {
                continue
            };
        todo[pivot_row] = false;

        let pivot_coefficient = equations[pivot_row][pivot_col];

        // eliminate pivot_col from every other relevant equation that has pivot_col
        // "relevant" is equations that haven't yet been used as pivots, but also SHOVEL and X
        // we want to keep modifying shovel and X until they only contain T and U
        for row in cols_to_rows[pivot_col]
            .indices_of_set_bits()
            .filter(|&row| todo[row] || row == shovel_row || row == x_row)
        {
            let other_coefficient = equations[row][pivot_col];

            // shrink coefficients where one can
            let gcd = gcd(pivot_coefficient, other_coefficient);
            let (pivot_coefficient, other_coefficient) =
                (pivot_coefficient / gcd, other_coefficient / gcd);

            // look at every column in the pivot row and the selected row
            for col in rows_to_cols[pivot_row]
                .union(rows_to_cols[row])
                .indices_of_set_bits()
            {
                let adjusted_value = pivot_coefficient * equations[row][col]
                    - other_coefficient * equations[pivot_row][col];
                equations[row][col] = adjusted_value;
                cols_to_rows[col].set(row, adjusted_value != 0);
                rows_to_cols[row].set(col, adjusted_value !=0);
            }
        }

        // if pivot_col was SHOVEL or X, that row is now the row we track to further simplify
        match pivot_col {
            SHOVEL => {
                shovel_row = pivot_row
            },
            X => {
                x_row = pivot_row
            },
            _ => {},
        }
    }

    let get_pos = |row: usize, col: usize| {
        let equation = &equations[row];
        format!("{},{}", equation[T] / equation[col], equation[U] / equation[col])
    };

    (get_pos(shovel_row, SHOVEL), get_pos(x_row, X))
}

#[test]
fn default() {
    let input = get_input(26, 7).unwrap();
    let (shovel, x) = solve(&input);
    assert_eq!("13156,13841".to_string(), shovel);
    assert_eq!("18726,13976".to_string(), x);
}

// Input solved (1.549ms)
// 1. 13156,13841
// 2. 18726,13976
// Total: 1.557ms