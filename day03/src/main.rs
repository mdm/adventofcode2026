use std::{env::args, fs::read_to_string, path::Path};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Ground,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => Err(anyhow::anyhow!("Invalid map tile!")),
        }
    }
}

fn parse<P>(filename: P) -> Vec<Vec<Tile>>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
        .collect()
}

fn solve_part1(map: &[Vec<Tile>]) -> u64 {
    let mut squares = 0;

    for top_left_y in 0..(map.len() - 1) {
        for top_left_x in 0..(map[0].len() - 1) {
            if matches!(map[top_left_y][top_left_x], Tile::Ground) {
                continue;
            }

            for size in 1..(map.len() - top_left_y).min(map[0].len() - top_left_x) {
                let bottom_right_y = top_left_y + size;
                let bottom_right_x = top_left_x + size;

                if matches!(map[top_left_y][bottom_right_x], Tile::Ground) {
                    continue;
                }

                if matches!(map[bottom_right_y][top_left_x], Tile::Ground) {
                    continue;
                }

                if matches!(map[bottom_right_y][bottom_right_x], Tile::Ground) {
                    continue;
                }

                squares += 1;
            }
        }
    }

    squares
}

fn safe_is_ground(map: &[Vec<Tile>], x: i64, y: i64) -> bool {
    if y < 0 || y >= map.len() as i64 || x < 0 || x >= map[0].len() as i64 {
        return true;
    }

    matches!(map[y as usize][x as usize], Tile::Ground)
}

fn solve_part2(map: &[Vec<Tile>]) -> u64 {
    let mut squares = 0;

    for anchor_y in 0..(map.len() - 1) {
        for anchor_x in 0..(map[0].len() - 1) {
            if matches!(map[anchor_y][anchor_x], Tile::Ground) {
                continue;
            }

            for size in 1..map.len().max(map[0].len()) {
                let anchor_y = anchor_y as i64;
                let anchor_x = anchor_x as i64;
                let size = size as i64;

                for a in 1..=size {
                    let b = size - a;

                    if safe_is_ground(map, anchor_x + a, anchor_y - b) {
                        continue;
                    }

                    if safe_is_ground(map, anchor_x + b, anchor_y + a) {
                        continue;
                    }

                    if safe_is_ground(map, anchor_x + a + b, anchor_y - b + a) {
                        continue;
                    }

                    squares += 1;
                }
            }
        }
    }

    squares
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let steps = parse(filename);
    let answer_part1 = solve_part1(&steps);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&steps);
    println!("{}", answer_part2);
}
