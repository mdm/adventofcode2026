use std::{cmp::Ordering, collections::HashSet, env::args, fs::read_to_string, path::Path};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operator {
    Add,
    Subtract,
}

#[derive(Debug, Clone)]
struct Condition {
    ordering: Ordering,
    value: i64,
}

#[derive(Debug, Clone)]
struct Instruction {
    operator: Operator,
    operand: i64,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        if let Some(condition) = &self.condition
            && acc.cmp(&condition.value) != condition.ordering
        {
            return acc;
        }

        match self.operator {
            Operator::Add => acc + self.operand,
            Operator::Subtract => self.operand - acc,
        }
    }

    fn reverse(&self, accs: &HashSet<i64>) -> HashSet<i64> {
        let mut prev_accs = HashSet::new();

        for acc in accs {
            let prev_acc = match self.operator {
                Operator::Add => acc - self.operand,
                Operator::Subtract => self.operand - acc,
            };

            match &self.condition {
                Some(Condition { ordering, value }) => {
                    if acc.cmp(value) != *ordering {
                        prev_accs.insert(*acc);
                    }

                    if prev_acc.cmp(value) == *ordering {
                        prev_accs.insert(prev_acc);
                    }
                }
                None => {
                    prev_accs.insert(prev_acc);
                }
            }
        }

        prev_accs
    }
}

impl TryFrom<&str> for Instruction {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut parts = value.split_ascii_whitespace();

        let operand1 = parts.nth(2).ok_or(anyhow::anyhow!("missing operand"))?;
        let operator = match parts.next() {
            Some("+") => Operator::Add,
            Some("-") => Operator::Subtract,
            invalid => anyhow::bail!("invalid operator: {invalid:?}"),
        };
        let operand2 = parts.next().ok_or(anyhow::anyhow!("missing operand"))?;
        let operand = match operator {
            Operator::Add => operand2.parse()?,
            Operator::Subtract => operand1.parse()?,
        };

        let condition = match parts.nth(2) {
            Some(">") => {
                let ordering = Ordering::Greater;
                let value = parts
                    .next()
                    .ok_or(anyhow::anyhow!("missing value"))?
                    .parse()?;
                Some(Condition { ordering, value })
            }
            Some("<") => {
                let ordering = Ordering::Less;
                let value = parts
                    .next()
                    .ok_or(anyhow::anyhow!("missing value"))?
                    .parse()?;
                Some(Condition { ordering, value })
            }
            Some(ordering) => anyhow::bail!("invalid ordering: {ordering:?}"),
            None => None,
        };

        Ok(Self {
            operator,
            operand,
            condition,
        })
    }
}

fn parse<P>(filename: P) -> Vec<Instruction>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .map(|line| line.try_into().unwrap())
        .collect()
}

fn solve_part1(instructions: &[Instruction]) -> i64 {
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.execute(acc);
    }

    acc
}

fn solve_part2(instructions: &[Instruction]) -> i64 {
    let mut accs = HashSet::new();
    accs.insert(2026);

    for (i, instruction) in instructions.iter().rev().enumerate() {
        dbg!(i, instructions.len());
        accs = instruction.reverse(&accs);
    }

    accs.len() as i64
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let answer_part1 = solve_part1(&parsed_input);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&parsed_input);
    println!("{}", answer_part2);
}
