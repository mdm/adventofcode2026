use std::{env::args, fmt::Display, fs::read_to_string, path::Path};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Tile {
    fn printing_time(&self) -> u64 {
        match *self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::TopLeft => 5,
            Self::TopRight => 7,
            Self::BottomLeft => 11,
            Self::BottomRight => 13,
            _ => 0,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::TopLeft),
            '7' => Ok(Self::TopRight),
            'L' => Ok(Self::BottomLeft),
            'J' => Ok(Self::BottomRight),
            _ => anyhow::bail!("invalid tile"),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstruction => write!(f, "#"),
            Self::Damaged => write!(f, "."),
            Self::Vertical => write!(f, "|"),
            Self::Horizontal => write!(f, "-"),
            Self::TopLeft => write!(f, "F"),
            Self::TopRight => write!(f, "7"),
            Self::BottomLeft => write!(f, "L"),
            Self::BottomRight => write!(f, "J"),
        }
    }
}

type Board = Vec<Vec<Tile>>;

fn parse<P>(filename: P) -> Vec<Vec<Tile>>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .map(|line| line.chars().map(|tile| tile.try_into().unwrap()).collect())
        .collect()
}

fn safe_get(x: i64, y: i64, board: &Board) -> Tile {
    if y < 0 || y >= board.len() as i64 || x < 0 || x >= board[0].len() as i64 {
        return Tile::Obstruction;
    }

    board[y as usize][x as usize]
}

fn fill_damaged(board: &mut Board) -> bool {
    let mut updates = Vec::new();

    let check = (0, 1);

    for (y, row) in board.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if *tile != Tile::Damaged {
                continue;
            }

            let mut candidates = vec![
                Tile::Vertical,
                Tile::Horizontal,
                Tile::TopLeft,
                Tile::TopRight,
                Tile::BottomLeft,
                Tile::BottomRight,
            ];

            // wants connection
            if matches!(
                safe_get(x as i64 - 1, y as i64, board),
                Tile::Horizontal | Tile::TopLeft | Tile::BottomLeft
            ) {
                candidates.retain(|candidate| {
                    matches!(
                        candidate,
                        Tile::Horizontal | Tile::TopRight | Tile::BottomRight
                    )
                });
            }
            // wants no connection
            if matches!(
                safe_get(x as i64 - 1, y as i64, board),
                Tile::Obstruction | Tile::Vertical | Tile::TopRight | Tile::BottomRight
            ) {
                candidates.retain(|candidate| {
                    matches!(candidate, Tile::Vertical | Tile::TopLeft | Tile::BottomLeft)
                });
            }
            if (x, y) == check {
                dbg!(&candidates);
            }

            // wants connection
            if matches!(
                safe_get(x as i64 + 1, y as i64, board),
                Tile::Horizontal | Tile::TopRight | Tile::BottomRight
            ) {
                candidates.retain(|candidate| {
                    matches!(
                        candidate,
                        Tile::Horizontal | Tile::TopLeft | Tile::BottomLeft
                    )
                });
            }
            // wants no connection
            if matches!(
                safe_get(x as i64 + 1, y as i64, board),
                Tile::Obstruction | Tile::Vertical | Tile::TopLeft | Tile::BottomLeft
            ) {
                candidates.retain(|candidate| {
                    matches!(
                        candidate,
                        Tile::Vertical | Tile::TopRight | Tile::BottomRight
                    )
                });
            }
            if (x, y) == check {
                dbg!(&candidates);
            }

            // wants connection
            if matches!(
                safe_get(x as i64, y as i64 - 1, board),
                Tile::Vertical | Tile::TopLeft | Tile::TopRight
            ) {
                candidates.retain(|candidate| {
                    matches!(
                        candidate,
                        Tile::Vertical | Tile::BottomLeft | Tile::BottomRight
                    )
                });
            }
            // wants no connection
            if matches!(
                safe_get(x as i64, y as i64 - 1, board),
                Tile::Obstruction | Tile::Horizontal | Tile::BottomLeft | Tile::BottomRight
            ) {
                candidates.retain(|candidate| {
                    matches!(candidate, Tile::Horizontal | Tile::TopLeft | Tile::TopRight)
                });
            }
            if (x, y) == check {
                dbg!(&candidates);
            }

            // wants connection
            if matches!(
                safe_get(x as i64, y as i64 + 1, board),
                Tile::Vertical | Tile::BottomLeft | Tile::BottomRight
            ) {
                candidates.retain(|candidate| {
                    matches!(candidate, Tile::Vertical | Tile::TopLeft | Tile::TopRight)
                });
            }
            // wants no connection
            if matches!(
                safe_get(x as i64, y as i64 + 1, board),
                Tile::Obstruction | Tile::Horizontal | Tile::TopLeft | Tile::TopRight
            ) {
                candidates.retain(|candidate| {
                    matches!(
                        candidate,
                        Tile::Horizontal | Tile::BottomLeft | Tile::BottomRight
                    )
                });
            }
            if (x, y) == check {
                dbg!(&candidates);
            }

            if candidates.len() == 1 {
                updates.push((x, y, candidates[0]));
            }
        }
    }

    let updated = !updates.is_empty();

    for (x, y, tile) in updates {
        board[y][x] = tile;
    }

    updated
}

fn solve_part1(board: &Board) -> u64 {
    let mut filled_board = board.clone();

    while fill_damaged(&mut filled_board) {}

    let mut us = 0;
    for (y, row) in filled_board.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if !matches!(tile, Tile::Obstruction | Tile::Damaged) {
                let position_factor = 1 + y + 1000 * x;
                us += tile.printing_time() * position_factor as u64;
            }
        }
    }

    us
}

fn solve_part2(board: &Board) -> u64 {
    0
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let answer_part1 = solve_part1(&parsed_input);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&parsed_input);
    println!("{}", answer_part2);
}
