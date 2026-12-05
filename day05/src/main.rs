use std::{env::args, fs::read_to_string, path::Path};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, previous: u64) -> u64 {
        match *self {
            Self::Append(number) => previous * 10 + number,
            Self::Multiply(number) => previous * number,
            Self::Divide(number) => previous / number,
            Self::Replace(number_old, number_new) => {
                let s = format!("{previous}");
                let old = format!("{number_old}");
                let new = format!("{number_new}");

                s.replace(&old, &new).parse().unwrap()
            }
            Self::Octal => {
                let s = format!("{previous:o}");

                s.parse().unwrap()
            }
            Self::Backspace => previous / 10,
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let append = regex::Regex::new(r"\[(\d)\]")?;
        if let Some(captures) = append.captures(value) {
            let number = captures
                .get(1)
                .ok_or(anyhow::anyhow!("no capture {value}"))?
                .as_str()
                .parse()?;
            return Ok(Self::Append(number));
        }

        let multiply = regex::Regex::new(r"\[\*(\d)\]")?;
        if let Some(captures) = multiply.captures(value) {
            let number = captures
                .get(1)
                .ok_or(anyhow::anyhow!("no capture {value}"))?
                .as_str()
                .parse()?;
            return Ok(Self::Multiply(number));
        }

        let divide = regex::Regex::new(r"\[/(\d)\]")?;
        if let Some(captures) = divide.captures(value) {
            let number = captures
                .get(1)
                .ok_or(anyhow::anyhow!("no capture {value}"))?
                .as_str()
                .parse()?;
            return Ok(Self::Divide(number));
        }

        let replace = regex::Regex::new(r"\[(\d)->(\d)\]")?;
        if let Some(captures) = replace.captures(value) {
            let number_old = captures
                .get(1)
                .ok_or(anyhow::anyhow!("no capture {value}"))?
                .as_str()
                .parse()?;
            let number_new = captures
                .get(2)
                .ok_or(anyhow::anyhow!("no capture {value}"))?
                .as_str()
                .parse()?;
            return Ok(Self::Replace(number_old, number_new));
        }

        if value == "[oct]" {
            return Ok(Self::Octal);
        }

        if value == "[bksp]" {
            return Ok(Self::Backspace);
        }

        Err(anyhow::anyhow!("Unable to parse button"))
    }
}

fn parse<P>(filename: P) -> Vec<Button>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .split_ascii_whitespace()
        .map(|w| w.try_into().unwrap())
        .collect()
}

// fn press_buttons(buttons: &[Button], values: Vec<u64>, depth: usize) -> Vec<u64> {
//     if depth == 0 {
//         return values;
//     }
//
//
// }

fn solve_part1(buttons: &[Button]) -> u64 {
    let mut history = vec![0];

    for _ in 0..3 {
        let mut results = Vec::new();

        for display in &history {
            for button in buttons {
                let result = button.press(*display);
                results.push(result);
            }
        }

        history.extend(results.iter());

        history.sort_unstable();
        history.dedup();
    }

    history.iter().sum()
}

fn solve_part2(buttons: &[Button]) -> u64 {
    let mut history = vec![0];

    let mut last_len = history.len();
    loop {
        let mut results = Vec::new();

        for display in &history {
            for button in buttons {
                let result = button.press(*display);
                if result < 10_000 {
                    results.push(result);
                }
            }
        }

        history.extend(results.iter());

        history.sort_unstable();
        history.dedup();

        if history.len() == last_len {
            break;
        }

        last_len = history.len();
    }

    history.iter().sum()
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let answer_part1 = solve_part1(&parsed_input);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&parsed_input);
    println!("{}", answer_part2);
}
