use std::{env::args, fs::read_to_string, path::Path};

#[derive(Debug)]
struct Parameters {
    seed: String,
    pw_start: u64,
    pw_len: u64,
}

fn parse<P>(filename: P) -> Parameters
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    let mut lines = raw_input.lines();
    let seed = lines
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .last()
        .unwrap()
        .to_string();
    let pw_start = lines
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();
    let pw_len = lines
        .next()
        .unwrap()
        .split_ascii_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();

    Parameters {
        seed,
        pw_start,
        pw_len,
    }
}

fn solve_part1(parameters: &Parameters) -> String {
    let mut input = parameters.seed.clone();
    let mut n = 1;
    while (input.len() as u64) < parameters.pw_start + parameters.pw_len {
        let output = input.chars().skip(n - 1).take(n).collect::<String>();

        input.extend(output.chars().rev());

        n += 1;
    }

    input[(parameters.pw_start as usize - 1)
        ..(parameters.pw_start as usize + parameters.pw_len as usize - 1)]
        .to_string()
}

fn window(position: u64, initial: u64) -> (u64, u64) {
    let mut n = 0;
    let mut n_len = initial;
    while n_len <= position {
        n += 1;
        n_len += n;
    }

    let start = n_len - n;
    let offset = position - start;

    (n, offset)
}

fn solve_part2(parameters: &Parameters) -> String {
    let real_pw_start = parameters.pw_start + 100000000000000;

    let mut password = String::new();
    for position in 0..parameters.pw_len {
        let mut position = real_pw_start + position - 1;
        while position >= parameters.seed.len() as u64 {
            let (n, offset) = window(position, parameters.seed.len() as u64);

            position = n - 1 + (n - offset - 1);
        }

        password.push(parameters.seed.chars().nth(position as usize).unwrap());
    }

    password
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let answer_part1 = solve_part1(&parsed_input);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&parsed_input);
    println!("{}", answer_part2);
}
