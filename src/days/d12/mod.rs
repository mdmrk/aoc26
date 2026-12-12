use crate::days::Day;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub struct D12;

struct Comp {
    doors: Vec<(u8, u64)>,
    dist: Vec<u64>,
}

struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(input: &str) -> (HashMap<char, usize>, Vec<Room>) {
    let lines: Vec<&str> = input.lines().map(|l| l.trim_end()).collect();
    let mut index = HashMap::new();
    let mut rooms = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i].trim();
        if l.starts_with("Room \"") {
            let name = l[6..].chars().next().unwrap();
            i += 1;
            let mut groups: Vec<Vec<&str>> = Vec::new();
            while groups.len() < 2 && i < lines.len() {
                while i < lines.len() && lines[i].trim().is_empty() {
                    i += 1;
                }
                let mut g = Vec::new();
                while i < lines.len() && !lines[i].trim().is_empty() {
                    g.push(lines[i].trim());
                    i += 1;
                }
                if !g.is_empty() {
                    groups.push(g);
                }
            }
            index.insert(name, rooms.len());
            rooms.push(Room {
                recursive: groups[0].iter().map(|s| s.chars().collect()).collect(),
                mundane: groups[1].iter().map(|s| s.bytes().collect()).collect(),
            });
        } else {
            i += 1;
        }
    }
    (index, rooms)
}

fn finalize(adj: &Vec<Vec<(usize, u64)>>, bdoors: &Vec<(usize, u8, u64)>) -> Vec<Comp> {
    let n = adj.len();
    let mut comp_of = vec![usize::MAX; n];
    let mut ncomp = 0;
    for &(s, _, _) in bdoors {
        if comp_of[s] != usize::MAX {
            continue;
        }
        let mut st = vec![s];
        comp_of[s] = ncomp;
        while let Some(u) = st.pop() {
            for &(v, _) in &adj[u] {
                if comp_of[v] == usize::MAX {
                    comp_of[v] = ncomp;
                    st.push(v);
                }
            }
        }
        ncomp += 1;
    }
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); ncomp];
    for (k, &(s, _, _)) in bdoors.iter().enumerate() {
        members[comp_of[s]].push(k);
    }
    let mut dist = vec![u64::MAX; n];
    let mut touched = Vec::new();
    let mut out = Vec::new();
    for m in members {
        if m.len() < 2 {
            continue;
        }
        let k = m.len();
        let mut mat = vec![0u64; k * k];
        for a in 0..k {
            let src = bdoors[m[a]].0;
            for &t in &touched {
                dist[t] = u64::MAX;
            }
            touched.clear();
            dist[src] = 0;
            touched.push(src);
            let mut pq = BinaryHeap::new();
            pq.push(Reverse((0u64, src)));
            while let Some(Reverse((d, u))) = pq.pop() {
                if d > dist[u] {
                    continue;
                }
                for &(v, w) in &adj[u] {
                    let nd = d + w;
                    if nd < dist[v] {
                        if dist[v] == u64::MAX {
                            touched.push(v);
                        }
                        dist[v] = nd;
                        pq.push(Reverse((nd, v)));
                    }
                }
            }
            for b in 0..k {
                mat[a * k + b] = dist[bdoors[m[b]].0];
            }
        }
        out.push(Comp {
            doors: m.iter().map(|&x| (bdoors[x].1, bdoors[x].2)).collect(),
            dist: mat,
        });
    }
    out
}

fn base(room: &Room) -> Vec<Comp> {
    let g = &room.mundane;
    let m = g.len();
    let mut adj = vec![Vec::new(); m * m];
    let mut bd = Vec::new();
    for y in 0..m {
        for x in 0..m {
            if g[y][x] != b'.' {
                continue;
            }
            let u = y * m + x;
            let dirs: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            for (dy, dx) in dirs {
                let ny = y as i64 + dy;
                let nx = x as i64 + dx;
                if ny >= 0
                    && nx >= 0
                    && (ny as usize) < m
                    && (nx as usize) < m
                    && g[ny as usize][nx as usize] == b'.'
                {
                    adj[u].push((ny as usize * m + nx as usize, 1));
                }
            }
            if y == 0 {
                bd.push((u, 0, x as u64));
            }
            if x == 0 {
                bd.push((u, 1, y as u64));
            }
            if x == m - 1 {
                bd.push((u, 2, y as u64));
            }
            if y == m - 1 {
                bd.push((u, 3, x as u64));
            }
        }
    }
    finalize(&adj, &bd)
}

fn compose(
    rooms: &Vec<Room>,
    index: &HashMap<char, usize>,
    prev: &Vec<Vec<Comp>>,
    side: u64,
) -> Vec<Vec<Comp>> {
    let mut out = Vec::new();
    for room in rooms {
        let grid = &room.recursive;
        let r = grid.len();
        let mut adj: Vec<Vec<(usize, u64)>> = Vec::new();
        let mut bd = Vec::new();
        let mut edge: Vec<HashMap<u64, usize>> = (0..r * r * 4).map(|_| HashMap::new()).collect();
        for y in 0..r {
            for x in 0..r {
                let ch = index[&grid[y][x]];
                for comp in &prev[ch] {
                    let k = comp.doors.len();
                    let start = adj.len();
                    for i in 0..k {
                        let mut l = Vec::with_capacity(k);
                        for j in 0..k {
                            if i != j {
                                l.push((start + j, comp.dist[i * k + j]));
                            }
                        }
                        adj.push(l);
                        let (sd, pos) = comp.doors[i];
                        let node = start + i;
                        edge[(y * r + x) * 4 + sd as usize].insert(pos, node);
                        match sd {
                            0 if y == 0 => bd.push((node, 0, x as u64 * side + pos)),
                            3 if y == r - 1 => bd.push((node, 3, x as u64 * side + pos)),
                            1 if x == 0 => bd.push((node, 1, y as u64 * side + pos)),
                            2 if x == r - 1 => bd.push((node, 2, y as u64 * side + pos)),
                            _ => {}
                        }
                    }
                }
            }
        }
        for y in 0..r {
            for x in 0..r {
                let mut pairs = Vec::new();
                if x + 1 < r {
                    pairs.push(((y * r + x) * 4 + 2, (y * r + x + 1) * 4 + 1));
                }
                if y + 1 < r {
                    pairs.push(((y * r + x) * 4 + 3, ((y + 1) * r + x) * 4));
                }
                for (ea, eb) in pairs {
                    let links: Vec<(usize, usize)> = edge[ea]
                        .iter()
                        .filter_map(|(p, &a)| edge[eb].get(p).map(|&b| (a, b)))
                        .collect();
                    for (a, b) in links {
                        adj[a].push((b, 1));
                        adj[b].push((a, 1));
                    }
                }
            }
        }
        out.push(finalize(&adj, &bd));
    }
    out
}

fn solve(input: &str, start: char, expansions: usize) -> usize {
    let (index, rooms) = parse(input);
    let mut s: Vec<Vec<Comp>> = rooms.iter().map(base).collect();
    let mut side = rooms[0].mundane.len() as u64;
    let r = rooms[0].recursive.len() as u64;
    for _ in 0..=expansions {
        s = compose(&rooms, &index, &s, side);
        side *= r;
    }
    let mut best = u64::MAX;
    for comp in &s[index[&start]] {
        let k = comp.doors.len();
        for i in 0..k {
            for j in 0..k {
                if comp.doors[i].0 == 1 && comp.doors[j].0 == 2 {
                    best = best.min(comp.dist[i * k + j]);
                }
            }
        }
    }
    best as usize
}

impl Day for D12 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        solve(input, 'T', 8)
    }

    fn part2(&self, _input: &String) -> usize {
        0
    }
}
