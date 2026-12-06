use std::{
    collections::{HashMap, HashSet, VecDeque},
    env::args,
    fs::read_to_string,
    path::Path,
};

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

    dbg!(&corners);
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
    // const FIXED_COORDINATES: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];
    const FIXED_COORDINATES: [(i64, i64); 3] = [(11, 20), (10, 22), (12, 20)];

    dbg!(grid);

    let coordinates = [1, 2, 3, 7].map(|id| {
        for (y, row) in grid.iter().enumerate() {
            for (x, light) in row.iter().enumerate() {
                if *light == id {
                    return (x as i64, y as i64);
                }
            }
        }

        unreachable!()
    });

    dbg!(coordinates);

    let a = 0;

    let b = if coordinates[a].0 != coordinates[1].0 {
        1
    } else {
        2
    };

    dbg!(
        FIXED_COORDINATES[a],
        FIXED_COORDINATES[b],
        coordinates[a],
        coordinates[b]
    );
    let stride_x = (FIXED_COORDINATES[a].0 - FIXED_COORDINATES[b].0) as f64
        / (coordinates[a].0 - coordinates[b].0) as f64;
    let offset_x = FIXED_COORDINATES[a].0 as f64 - (stride_x * coordinates[a].0 as f64);

    let b = if coordinates[a].1 != coordinates[1].1 {
        1
    } else {
        2
    };

    let stride_y = (FIXED_COORDINATES[a].1 - FIXED_COORDINATES[b].1) as f64
        / (coordinates[a].1 - coordinates[b].1) as f64;
    let offset_y = FIXED_COORDINATES[a].1 as f64 - (stride_y * coordinates[a].1 as f64);

    dbg!(offset_x, stride_x, offset_y, stride_y);

    let x = offset_x + stride_x * coordinates[3].0 as f64;
    let y = offset_y + stride_y * coordinates[3].1 as f64;

    assert_eq!(
        (
            offset_x + stride_x * coordinates[0].0 as f64,
            offset_y + stride_y * coordinates[0].1 as f64
        ),
        (FIXED_COORDINATES[0].0 as f64, FIXED_COORDINATES[0].1 as f64),
        "@1"
    );

    assert_eq!(
        (
            offset_x + stride_x * coordinates[1].0 as f64,
            offset_y + stride_y * coordinates[1].1 as f64
        ),
        (FIXED_COORDINATES[1].0 as f64, FIXED_COORDINATES[1].1 as f64),
        "@2"
    );

    assert_eq!(
        (
            offset_x + stride_x * coordinates[2].0 as f64,
            offset_y + stride_y * coordinates[2].1 as f64
        ),
        (FIXED_COORDINATES[2].0 as f64, FIXED_COORDINATES[2].1 as f64),
        "@3"
    );

    (x as i64, y as i64)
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
