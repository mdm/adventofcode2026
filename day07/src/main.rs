use std::{collections::HashMap, env::args, fs::read_to_string, path::Path};

#[derive(Debug, Clone, PartialEq)]
enum Location {
    Exact(i64, i64),
    Relative(String, i64, i64),
    Halfway(String, String),
}

impl TryFrom<String> for Location {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.starts_with("is at") {
            let location = value
                .split_ascii_whitespace()
                .last()
                .and_then(|loc| loc.split_once(','))
                .ok_or_else(|| anyhow::anyhow!("invalid exact location"))?;
            let x = location.0.parse()?;
            let y = location.1.parse()?;

            return Ok(Self::Exact(x, y));
        }
        if value.starts_with("is between") {
            let mut parts = value.split_ascii_whitespace().skip(2);
            let a = parts
                .next()
                .ok_or_else(|| anyhow::anyhow!("invalid halfway location"))?;
            let _ = parts
                .next()
                .ok_or_else(|| anyhow::anyhow!("invalid halfway location"))?;
            let b = parts
                .next()
                .ok_or_else(|| anyhow::anyhow!("invalid halfway location"))?;

            return Ok(Self::Halfway(a.to_string(), b.to_string()));
        }

        let mut parts = value.split_ascii_whitespace().skip(1);
        let offset = parts
            .next()
            .ok_or_else(|| anyhow::anyhow!("invalid relative location"))?;
        let other = parts
            .last()
            .ok_or_else(|| anyhow::anyhow!("invalid relative location"))?;
        let (x, y) = offset
            .split_once(',')
            .ok_or_else(|| anyhow::anyhow!("invalid relative location"))?;
        let x = x.trim_prefix('+').parse()?;
        let y = y.trim_prefix('+').parse()?;

        Ok(Self::Relative(other.to_string(), x, y))
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Instruction {
    object: String,
    location: Location,
}

impl TryFrom<String> for Instruction {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let (object, location) = value
            .split_once(' ')
            .ok_or_else(|| anyhow::anyhow!("invalid instruction"))?;

        let object = object.to_string();
        let location = location.to_string();
        let location = location.try_into().unwrap();

        Ok(Self { object, location })
    }
}

fn parse<P>(filename: P) -> Vec<Instruction>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .map(|line| line.to_string().try_into().unwrap())
        .collect()
}

fn find_simple(target: &str, instructions: &[Instruction]) -> (i64, i64) {
    let mut current_instructions = instructions.to_vec();

    let mut next_instructions = Vec::new();
    loop {
        let mut updates = 0;
        for instruction in &current_instructions {
            match &instruction.location {
                Location::Exact(x, y) => {
                    if instruction.object == target {
                        return (*x, *y);
                    }

                    next_instructions.push(instruction.clone());
                }
                Location::Relative(other, offset_x, offset_y) => {
                    if let Some(Location::Exact(x, y)) = current_instructions
                        .iter()
                        .find(|i| i.object == *other)
                        .map(|i| &i.location)
                    {
                        next_instructions.push(Instruction {
                            object: instruction.object.clone(),
                            location: Location::Exact(x + offset_x, y + offset_y),
                        });

                        updates += 1;
                    } else {
                        next_instructions.push(instruction.clone());
                    }
                }
                Location::Halfway(a, b) => {
                    if let (Some(Location::Exact(a_x, a_y)), Some(Location::Exact(b_x, b_y))) = (
                        current_instructions
                            .iter()
                            .find(|i| i.object == *a)
                            .map(|i| &i.location),
                        current_instructions
                            .iter()
                            .find(|i| i.object == *b)
                            .map(|i| &i.location),
                    ) {
                        next_instructions.push(Instruction {
                            object: instruction.object.clone(),
                            location: Location::Exact((a_x + b_x) / 2, (a_y + b_y) / 2),
                        });

                        updates += 1;
                    } else {
                        next_instructions.push(instruction.clone());
                    }
                }
            }
        }

        if updates == 0 {
            break;
        }

        current_instructions = std::mem::take(&mut next_instructions);
    }

    panic!("not found");
}

fn find_recursive(target: &str, instructions: &[Instruction]) -> Option<(i64, i64)> {
    let (with_target, without_target): (Vec<_>, Vec<_>) =
        instructions.iter().cloned().partition(|i| {
            i.object == target
                || match &i.location {
                    Location::Exact(_, _) => false,
                    Location::Relative(other, _, _) => other == target,
                    Location::Halfway(a, b) => a == target || b == target,
                }
        });

    if target == "CMSS" {
        dbg!(&with_target, &without_target);
    }

    // if with_target.is_empty() {
    //     dbg!(target);
    // }

    for instruction in with_target {
        match instruction.location {
            Location::Exact(x, y) => return Some((x, y)),
            Location::Relative(other, offset_x, offset_y) => {
                if instruction.object == target
                    && let Some((x, y)) = find_recursive(&other, &without_target)
                {
                    return Some((x + offset_x, y + offset_y));
                }
                if other == target
                    && let Some((x, y)) = find_recursive(&instruction.object, &without_target)
                {
                    return Some((x - offset_x, y - offset_y));
                }
            }
            Location::Halfway(a, b) => {
                if instruction.object == target
                    && let Some((a_x, a_y)) = find_recursive(&a, &without_target)
                    && let Some((b_x, b_y)) = find_recursive(&b, &without_target)
                {
                    return Some(((a_x + b_x) / 2, (a_y + b_y) / 2));
                }
                if a == target
                    && let Some((x, y)) = find_recursive(&instruction.object, &without_target)
                    && let Some((b_x, b_y)) = find_recursive(&b, &without_target)
                {
                    return Some((2 * x - b_x, 2 * y - b_y));
                }
                if b == target
                    && let Some((x, y)) = find_recursive(&instruction.object, &without_target)
                    && let Some((a_x, a_y)) = find_recursive(&a, &without_target)
                {
                    return Some((2 * x - a_x, 2 * y - a_y));
                }
            }
        }
    }

    None
}

fn solve_part1(instructions: &[Instruction]) -> (i64, i64) {
    find_simple("SHOVEL", instructions)
}

fn solve_part2(instructions: &[Instruction]) -> (i64, i64) {
    let mut enriched = Vec::new();
    for (i, instruction_i) in instructions.iter().enumerate() {
        for (j, instruction_j) in instructions.iter().enumerate() {
            if j <= i {
                continue;
            }

            let (Location::Halfway(a, b), Location::Halfway(c, d)) =
                (&instruction_i.location, &instruction_j.location)
            else {
                continue;
            };

            let mut counts = HashMap::new();
            for object in [&instruction_i.object, &instruction_j.object, a, b, c, d] {
                counts
                    .entry(object)
                    .and_modify(|count| *count += 1)
                    .or_insert(1);
            }

            let singletons: Vec<_> = counts
                .iter()
                .filter_map(|(object, count)| if *count == 1 { Some(*object) } else { None })
                .collect();

            if singletons.len() != 2 {
                continue;
            }

            enriched.push(Instruction {
                object: singletons[0].clone(),
                location: Location::Relative(singletons[1].clone(), 0, 0),
            });
        }
    }

    dbg!(&enriched);

    enriched.extend(instructions.iter().cloned());

    find_recursive("X", &enriched).unwrap()
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let answer_part1 = solve_part1(&parsed_input);
    println!("{},{}", answer_part1.0, answer_part1.1);
    let answer_part2 = solve_part2(&parsed_input);
    println!("{},{}", answer_part2.0, answer_part2.1);
}
