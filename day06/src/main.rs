use std::{
    collections::{HashMap, HashSet, VecDeque},
    env::args,
    fs::read_to_string,
    path::Path,
};

use crate::linear_system::LinearSystem;

mod linear_system;

type LightPair = (u64, u64);

fn parse<P>(filename: P) -> Vec<LightPair>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .lines()
        .flat_map(|line| {
            let group = line.split_once('-').unwrap();
            let a = group.0.parse().unwrap();
            group.1.split(',').map(move |b| (a, b.parse().unwrap()))
        })
        .collect()
}

fn grid_size(pairs: &[LightPair]) -> u64 {
    let mut size = 2;
    loop {
        let connections = 2 * size * (size - 1);

        if connections == pairs.len() {
            return size as u64;
        }

        size += 1;
    }
}

fn corners(pairs: &[LightPair]) -> Vec<u64> {
    let mut lights = HashMap::new();
    for (a, b) in pairs {
        lights.entry(a).and_modify(|count| *count += 1).or_insert(1);
        lights.entry(b).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut corners = lights
        .into_iter()
        .filter(|(_, count)| *count == 2)
        .map(|(light, _)| *light)
        .collect::<Vec<_>>();

    corners.sort();
    let distances = bfs(corners[0], pairs);
    corners.sort_by_key(|corner| distances[corner]);

    corners
}

fn bfs(start: u64, pairs: &[LightPair]) -> HashMap<u64, u64> {
    let mut queue = VecDeque::new();
    queue.push_back(start);
    let mut visited = HashMap::new();
    visited.insert(start, 0);
    while let Some(current) = queue.pop_front() {
        let distance = visited[&current];

        for (pair_a, pair_b) in pairs {
            if *pair_a == current && !visited.contains_key(pair_b) {
                queue.push_back(*pair_b);
                visited.insert(*pair_b, distance + 1);
            }

            if *pair_b == current && !visited.contains_key(pair_a) {
                queue.push_back(*pair_a);
                visited.insert(*pair_a, distance + 1);
            }
        }
    }

    visited
}

fn fill_grid(pairs: &[LightPair]) -> Vec<Vec<u64>> {
    let size = grid_size(pairs);

    let corners = corners(pairs);
    let distances = corners
        .iter()
        .map(|corner| bfs(*corner, pairs))
        .collect::<Vec<_>>();

    let mut lights = HashSet::new();
    for (a, b) in pairs {
        lights.insert(*a);
        lights.insert(*b);
    }

    let mut grid = vec![vec![0; size as usize]; size as usize];
    for light in &lights {
        for y in 0..size {
            for x in 0..size {
                if [
                    distances[0][light] == x + y,
                    distances[1][light] == (size - x - 1) + y,
                    distances[2][light] == x + (size - y - 1),
                    distances[3][light] == (size - x - 1) + (size - y - 1),
                ]
                .iter()
                .all(|condition| *condition)
                {
                    grid[y as usize][x as usize] = *light;
                }
            }
        }
    }

    grid
}

fn solve_part1(grid: &[Vec<u64>]) -> u64 {
    let middle = grid.len() / 2;
    grid[middle][middle]
}

fn solve_part2(grid: &[Vec<u64>]) -> (i64, i64) {
    const FIXED_COORDINATES: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];

    let coordinates = [1, 2, 3, 2026].map(|id| {
        for (y, row) in grid.iter().enumerate() {
            for (x, light) in row.iter().enumerate() {
                if *light == id {
                    return [x as i64, y as i64, 1];
                }
            }
        }

        unreachable!()
    });

    let mut system_x = LinearSystem::new();
    for (lhs, rhs) in coordinates.iter().zip(FIXED_COORDINATES.iter()) {
        system_x.add_equation(lhs.iter(), rhs.0).unwrap();
    }
    let solution_x = system_x.solve().expect("linear system has no solution");
    let x = solution_x
        .iter()
        .zip(coordinates[3].iter())
        .map(|(c, x)| c.unwrap_or(0) * x)
        .sum();

    let mut system_y = LinearSystem::new();
    for (lhs, rhs) in coordinates.iter().zip(FIXED_COORDINATES.iter()) {
        system_y.add_equation(lhs.iter(), rhs.1).unwrap();
    }
    let solution_y = system_y.solve().expect("linear system has no solution");
    let y = solution_y
        .iter()
        .zip(coordinates[3].iter())
        .map(|(c, x)| c.unwrap_or(0) * x)
        .sum();

    (x, y)
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let grid = fill_grid(&parsed_input);
    let answer_part1 = solve_part1(&grid);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&grid);
    println!("{},{}", answer_part2.0, answer_part2.1);
}
