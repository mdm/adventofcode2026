use std::{collections::HashMap, env::args, fs::read_to_string, path::Path};

fn parse<P>(filename: P) -> Vec<i32>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .map(|line| line.parse().expect("Unable to parse ID"))
        .collect::<Vec<_>>()
}

fn sorted_histogram(ids: &[i32]) -> Vec<(&i32, i32)> {
    let mut histogram = HashMap::new();
    for id in ids {
        histogram
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut flat_list = histogram.into_iter().collect::<Vec<_>>();
    flat_list.sort_by_key(|(_, count)| *count);

    flat_list
}

fn solve_part1(ids: &[i32]) -> i32 {
    sorted_histogram(ids)
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product()
}

fn solve_part2(ids: &[i32]) -> i32 {
    sorted_histogram(ids)
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product()
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let ids = parse(filename);
    let answer_part1 = solve_part1(&ids);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&ids);
    println!("{}", answer_part2);
}
