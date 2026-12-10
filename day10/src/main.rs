use std::{
    collections::{HashMap, VecDeque},
    env::args,
    fs::read_to_string,
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            _ => anyhow::bail!("invalid tile"),
        }
    }
}

type Map = Vec<Vec<Tile>>;

fn parse<P>(filename: P) -> Vec<Map>
where
    P: AsRef<Path>,
{
    let raw_input = read_to_string(filename).expect("Failed to read input file");

    raw_input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
                .collect()
        })
        .collect()
}

fn bfs(start: (i64, i64), map: &Map) -> Option<(u64, (i64, i64))> {
    let mut queue = VecDeque::new();
    queue.push_back(start);
    let mut visited = HashMap::new();
    visited.insert(start, 0);
    while let Some(current) = queue.pop_front() {
        let distance = visited[&current];

        if map[current.1 as usize][current.0 as usize] == Tile::Shelter {
            return Some((distance, current));
        }

        for step in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            let x = current.0 + step.0;
            let y = current.1 + step.1;

            if matches!(map[y as usize][x as usize], Tile::Path | Tile::Shelter)
                && !visited.contains_key(&(x, y))
            {
                queue.push_back((x, y));
                visited.insert((x, y), distance + 1);
            }
        }
    }

    None
}

fn a_star(start: &[(i64, i64)], shelters: &[(i64, i64)], map: &Map) -> Option<u64> {
    let start = start.to_vec();
    let mut queue = priority_queue::PriorityQueue::new();
    queue.push(start.clone(), 0);
    let mut visited = HashMap::new();
    visited.insert(start, 0);
    while let Some((current, _)) = queue.pop() {
        let distance = visited[&current];

        if current
            .iter()
            .all(|(x, y)| map[*y as usize][*x as usize] == Tile::Shelter)
        {
            return Some(distance);
        }

        for step in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            let mut next = Vec::new();
            let mut updated = false;
            for robot in &current {
                let x = robot.0 + step.0;
                let y = robot.1 + step.1;

                if map[y as usize][x as usize] != Tile::Crystal {
                    next.push((x, y));
                    updated = true;
                } else {
                    next.push(*robot);
                }
            }

            if !updated {
                continue;
            }

            visited
                .entry(next.clone())
                .and_modify(|shortest| {
                    if distance + 1 < *shortest {
                        *shortest = distance + 1
                    }
                })
                .or_insert_with(|| {
                    let priority = current
                        .iter()
                        .enumerate()
                        .map(|(i, robot)| {
                            (robot.0 - shelters[i].0).abs() + (robot.1 - shelters[i].1).abs()
                        })
                        .sum::<i64>()
                        + current.len() as i64 * (distance as i64 + 1);
                    queue.push(next, -priority);
                    distance + 1
                });
        }
    }

    None
}

fn solve_part1(regions: &[Map]) -> u64 {
    let mut product = 1;
    for region in regions {
        let mut sum = 0;
        for (y, row) in region.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if *tile == Tile::Robot {
                    sum += bfs((x as i64, y as i64), region).unwrap().0;
                }
            }
        }
        product *= sum;
    }

    product
}

fn solve_part2(regions: &[Map]) -> u64 {
    let mut product = 1;
    for region in regions.iter() {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        for (y, row) in region.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if *tile == Tile::Robot {
                    robots.push((x as i64, y as i64));
                    shelters.push(bfs((x as i64, y as i64), region).unwrap().1);
                }
            }
        }

        product *= a_star(&robots, &shelters, region).unwrap();
    }

    product
}

fn main() {
    let filename = args().nth(1).unwrap_or("input.txt".to_string());
    let parsed_input = parse(filename);
    let answer_part1 = solve_part1(&parsed_input);
    println!("{}", answer_part1);
    let answer_part2 = solve_part2(&parsed_input);
    println!("{}", answer_part2);
}
