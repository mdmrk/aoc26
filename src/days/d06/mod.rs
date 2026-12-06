use std::collections::{HashMap, VecDeque};

use crate::days::Day;

pub struct D06;

type Graph = HashMap<usize, Vec<usize>>;
type Target = (usize, (isize, isize));

const TARGETS: [Target; 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const QUERY: usize = 2026;

fn build_graph(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (a, rest) = line.split_once('-').unwrap();
        let a: usize = a.trim().parse().unwrap();
        graph.entry(a).or_default();

        for n in rest.split(',') {
            let b: usize = n.trim().parse().unwrap();

            graph.entry(a).or_default().push(b);
            graph.entry(b).or_default().push(a);
        }
    }

    for neighbors in graph.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    graph
}

fn bfs(graph: &Graph, start: usize) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        for &neighbor in &graph[&current] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, distance + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn get_positions(graph: &Graph) -> HashMap<usize, (usize, usize)> {
    let size = graph.len().isqrt();
    assert_eq!(size * size, graph.len(), "grid is not square");

    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect();

    let a = corners[0];
    let da = bfs(graph, a);
    let b = *corners
        .iter()
        .find(|&&c| c != a && da[&c] == size - 1)
        .unwrap();
    let db = bfs(graph, b);

    graph
        .keys()
        .map(|&id| {
            let (d1, d2) = (da[&id], db[&id]);
            let x = (d1 + size - 1 - d2) / 2;
            let y = d1 - x;

            (id, (x, y))
        })
        .collect()
}

fn solve(input: &str) -> usize {
    let graph = build_graph(input);
    let size = graph.len().isqrt();
    let mid = size / 2;

    get_positions(&graph)
        .into_iter()
        .find(|&(_, p)| p == (mid, mid))
        .map(|(id, _)| id)
        .unwrap()
}

fn orient(
    positions: &HashMap<usize, (usize, usize)>,
    size: usize,
    targets: &[Target],
    query: usize,
) -> (usize, usize) {
    let transform = |(x, y): (usize, usize), swap: bool, flip_x: bool, flip_y: bool| {
        let (mut x, mut y) = if swap { (y, x) } else { (x, y) };

        if flip_x {
            x = size - 1 - x;
        }
        if flip_y {
            y = size - 1 - y;
        }

        (x as isize, y as isize)
    };

    for swap in [false, true] {
        for flip_x in [false, true] {
            for flip_y in [false, true] {
                let (first_id, first_target) = targets[0];
                let p1 = transform(positions[&first_id], swap, flip_x, flip_y);
                let offset = (first_target.0 - p1.0, first_target.1 - p1.1);

                let valid = targets.iter().all(|&(id, target)| {
                    let p = transform(positions[&id], swap, flip_x, flip_y);
                    (p.0 + offset.0, p.1 + offset.1) == target
                });

                if valid {
                    let p = transform(positions[&query], swap, flip_x, flip_y);
                    return ((p.0 + offset.0) as usize, (p.1 + offset.1) as usize);
                }
            }
        }
    }

    unreachable!("No valid grid orientation found")
}

fn solve_part2(input: &str) -> (usize, usize) {
    let graph = build_graph(input);
    let positions = get_positions(&graph);

    orient(&positions, graph.len().isqrt(), &TARGETS, QUERY)
}

impl Day for D06 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        solve(input)
    }

    fn part2(&self, input: &String) -> usize {
        let (x, y) = solve_part2(input);
        println!("coords: {x},{y}");
        x
    }
}
