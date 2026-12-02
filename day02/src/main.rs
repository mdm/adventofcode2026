use std::{env::args, fs::read_to_string, path::Path};

use num_enum::{IntoPrimitive, TryFromPrimitive};

#[derive(Debug, Clone, Copy, PartialEq, IntoPrimitive, TryFromPrimitive)]
#[repr(i64)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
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

fn parse<P>(filename: P) -> Vec<Waypoint>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .trim()
        .chars()
        .map(|c| c.try_into().unwrap())
        .collect()
}

fn solve_part1(steps: &[Waypoint]) -> i64 {
    let mut current = &Waypoint::Red;
    let mut distance = 0;

    for next in steps.iter() {
        let diff = i64::from(*next) - i64::from(*current);
        if diff <= 0 {
            distance += 6;
        }
        distance += diff;
        current = next;
    }

    distance
}

fn solve_part2(steps: &[Waypoint]) -> i64 {
    let mut current = Waypoint::Red;
    let mut rearranged = steps.to_vec();

    for i in 0..rearranged.len() {
        for offset in 0..6 {
            let candidate =
                Waypoint::try_from((i64::from(current) - offset).rem_euclid(6)).unwrap();
            if let Some(position) = rearranged[i..].iter().position(|s| s == &candidate) {
                rearranged.swap(i, i + position);
                current = candidate;
                break;
            }
        }
    }

    solve_part1(&rearranged)
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let steps = parse(filename);
    let answer_part1 = solve_part1(&steps);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&steps);
    println!("{}", answer_part2);
}
