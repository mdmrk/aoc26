use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use crate::days::Day;

pub struct D10;

fn solve_labe(region: Vec<&str>, start: (usize, usize), end: (usize, usize)) -> usize {
    let rows = region.len();
    let cols = region[0].len();

    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    queue.push_back(start);

    let mut visited: Vec<Vec<bool>> = vec![vec![false; cols]; rows];
    visited[start.0][start.1] = true;

    let mut steps = 0;
    while !queue.is_empty() {
        for _ in 0..queue.len() {
            let (r, c) = queue.pop_front().unwrap();
            if (r, c) == end {
                return steps;
            }
            for (nr, nc) in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
                if !visited[nr][nc] && region[nr].as_bytes()[nc] != b'#' {
                    visited[nr][nc] = true;
                    queue.push_back((nr, nc));
                }
            }
        }
        steps += 1;
    }

    0
}

fn solve_region(region: Vec<&str>) -> usize {
    let robots: Vec<(usize, usize)> = region[1]
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == '@')
        .map(|(i, _)| (1, i))
        .collect();
    let exits: Vec<(usize, usize)> = region[region.len() - 2]
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == 'S')
        .map(|(i, _)| (region.len() - 2, i))
        .collect();

    (0..robots.len())
        .map(|i| solve_labe(region.clone(), robots[i], exits[i]))
        .sum()
}

fn solve_broadcast(region: Vec<&str>) -> usize {
    let cols = region[0].len();
    let grid: Vec<u8> = region.iter().flat_map(|l| l.bytes()).collect();
    let dirs = [cols.wrapping_neg(), cols, usize::MAX, 1];

    let robots: Vec<usize> = (0..grid.len()).filter(|&p| grid[p] == b'@').collect();
    let n = robots.len();

    let mut cells: Vec<Vec<usize>> = Vec::new();
    let mut moves: Vec<Vec<[usize; 4]>> = Vec::new();
    let mut prevs: Vec<Vec<[Vec<usize>; 4]>> = Vec::new();
    for &start in &robots {
        let mut local: HashMap<usize, usize> = HashMap::new();
        let mut comp: Vec<usize> = vec![start];
        local.insert(start, 0);
        let mut i = 0;
        while i < comp.len() {
            for d in dirs {
                let q = comp[i].wrapping_add(d);
                if grid[q] != b'#' && !local.contains_key(&q) {
                    local.insert(q, comp.len());
                    comp.push(q);
                }
            }
            i += 1;
        }
        let mv: Vec<[usize; 4]> = comp
            .iter()
            .map(|&p| dirs.map(|d| local.get(&p.wrapping_add(d)).copied().unwrap_or(local[&p])))
            .collect();
        let mut pv: Vec<[Vec<usize>; 4]> = vec![Default::default(); comp.len()];
        for a in 0..comp.len() {
            for d in 0..4 {
                pv[mv[a][d]][d].push(a);
            }
        }
        cells.push(comp);
        moves.push(mv);
        prevs.push(pv);
    }

    let mut pairs: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); n]; n];
    for i in 0..n {
        for j in i..n {
            let (ni, nj) = (cells[i].len(), cells[j].len());
            let mut dist: Vec<usize> = vec![usize::MAX; ni * nj];
            let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
            for a in 0..ni {
                for b in 0..nj {
                    if grid[cells[i][a]] == b'S' && grid[cells[j][b]] == b'S' {
                        dist[a * nj + b] = 0;
                        queue.push_back((a, b));
                    }
                }
            }
            while let Some((a, b)) = queue.pop_front() {
                for d in 0..4 {
                    for &pa in &prevs[i][a][d] {
                        for &pb in &prevs[j][b][d] {
                            if dist[pa * nj + pb] == usize::MAX {
                                dist[pa * nj + pb] = dist[a * nj + b] + 1;
                                queue.push_back((pa, pb));
                            }
                        }
                    }
                }
            }
            pairs[i][j] = dist;
        }
    }

    let h = |state: &Vec<usize>| {
        (0..n)
            .flat_map(|i| (i..n).map(move |j| (i, j)))
            .map(|(i, j)| pairs[i][j][state[i] * cells[j].len() + state[j]])
            .max()
            .unwrap()
    };

    let start: Vec<usize> = vec![0; n];
    if h(&start) == usize::MAX {
        return 0;
    }

    let mut heap: BinaryHeap<Reverse<(usize, usize, Vec<usize>)>> = BinaryHeap::new();
    heap.push(Reverse((h(&start), 0, start.clone())));

    let mut best: HashMap<Vec<usize>, usize> = HashMap::new();
    best.insert(start, 0);

    while let Some(Reverse((_, steps, state))) = heap.pop() {
        if best[&state] < steps {
            continue;
        }
        if (0..n).all(|i| grid[cells[i][state[i]]] == b'S') {
            return steps;
        }
        for d in 0..4 {
            let next: Vec<usize> = (0..n).map(|i| moves[i][state[i]][d]).collect();
            let hn = h(&next);
            if hn != usize::MAX && best.get(&next).map_or(true, |&b| steps + 1 < b) {
                best.insert(next.clone(), steps + 1);
                heap.push(Reverse((steps + 1 + hn, steps + 1, next)));
            }
        }
    }

    0
}

impl Day for D10 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let regions: Vec<Vec<&str>> = input.split("\n\n").map(|r| r.lines().collect()).collect();
        regions.iter().map(|r| solve_region(r.clone())).product()
    }

    fn part2(&self, input: &String) -> usize {
        let regions: Vec<Vec<&str>> = input.split("\n\n").map(|r| r.lines().collect()).collect();
        regions.iter().map(|r| solve_broadcast(r.clone())).product()
    }
}
