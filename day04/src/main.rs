use std::{env::args, fs::read_to_string, path::Path};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Any,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(Self::Any),
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(anyhow::anyhow!("Invalid waypoint!")),
        }
    }
}

fn parse<P>(filename: P) -> Vec<Vec<Color>>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .map(|l| l.chars().map(|c| c.try_into().unwrap()).collect())
        .collect()
}

fn min_instructions(barcode: &[Color]) -> u64 {
    let candidates = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    for num_instructions in 1..=barcode.len() {
        let mut all_valid = true;

        for instruction in 0..num_instructions {
            let mut instruction_valid = false;
            for candidate in candidates {
                let mut position = instruction;
                let mut candidate_valid = true;
                while position < barcode.len() {
                    if barcode[position] != Color::Any && barcode[position] != candidate {
                        candidate_valid = false;
                        break;
                    }

                    position += num_instructions;
                }

                if candidate_valid {
                    instruction_valid = true;
                    break;
                }
            }

            if !instruction_valid {
                all_valid = false;
                break;
            }
        }

        if all_valid {
            return num_instructions as u64;
        }
    }

    unreachable!()
}

fn solve_part1(barcodes: &[Vec<Color>]) -> u64 {
    barcodes.iter().map(|b| min_instructions(b)).sum()
}

fn solve_part2(barcodes: &[Vec<Color>]) -> u64 {
    let one_barcode = barcodes.concat();

    min_instructions(&one_barcode)
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let barcodes = parse(filename);
    let answer_part1 = solve_part1(&barcodes);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&barcodes);
    println!("{}", answer_part2);
}
