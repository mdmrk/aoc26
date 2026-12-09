use crate::days::Day;

pub struct D09;

fn check_pos(mobo: &Vec<Vec<char>>, x: usize, y: usize) -> Option<char> {
    if mobo[x][y] != '.' {
        return None;
    }

    let nrows = mobo.len();
    let ncols = mobo[0].len();

    let t = x > 0 && (['.', '7', 'F', '|'].contains(&mobo[x - 1][y]));
    let b = x + 1 < nrows && (['.', 'J', 'L', '|'].contains(&mobo[x + 1][y]));
    let l = y > 0 && (['.', 'F', 'L', '-'].contains(&mobo[x][y - 1]));
    let r = y + 1 < ncols && (['.', 'J', '7', '-'].contains(&mobo[x][y + 1]));

    let mt = t && mobo[x - 1][y] != '.';
    let mb = b && mobo[x + 1][y] != '.';
    let ml = l && mobo[x][y - 1] != '.';
    let mr = r && mobo[x][y + 1] != '.';

    let mut options = [
        ('|', [true, true, false, false]),
        ('L', [true, false, false, true]),
        ('J', [true, false, true, false]),
        ('F', [false, true, false, true]),
        ('7', [false, true, true, false]),
        ('-', [false, false, true, true]),
    ]
    .into_iter()
    .filter(|(_, d)| {
        let can = [t, b, l, r];
        let must = [mt, mb, ml, mr];
        (0..4).all(|k| if d[k] { can[k] } else { !must[k] })
    });

    match (options.next(), options.next()) {
        (Some((c, _)), None) => Some(c),
        _ => None,
    }
}

fn edges_of(c: usize, nr: usize, nc: usize) -> [Option<usize>; 4] {
    let (i, j) = (c / nc, c % nc);
    [
        if i > 0 { Some(2 * (c - nc) + 1) } else { None },
        if i + 1 < nr { Some(2 * c + 1) } else { None },
        if j > 0 { Some(2 * (c - 1)) } else { None },
        if j + 1 < nc { Some(2 * c) } else { None },
    ]
}

fn ends(e: usize, nc: usize) -> (usize, usize) {
    (e / 2, if e % 2 == 0 { e / 2 + 1 } else { e / 2 + nc })
}

fn find(uf: &mut Vec<usize>, mut a: usize) -> usize {
    while uf[a] != a {
        uf[a] = uf[uf[a]];
        a = uf[a];
    }
    a
}

fn propagate(st: &mut Vec<i8>, cells: &Vec<usize>, nr: usize, nc: usize) -> bool {
    let n = nr * nc;
    loop {
        let mut changed = false;

        for &c in cells {
            let es = edges_of(c, nr, nc);
            let (mut on, mut unk) = (0, 0);
            for e in es.iter().flatten() {
                match st[*e] {
                    1 => on += 1,
                    -1 => unk += 1,
                    _ => {}
                }
            }
            if on > 2 || on + unk < 2 {
                return false;
            }
            if unk > 0 && (on == 2 || on + unk == 2) {
                let v = if on == 2 { 0 } else { 1 };
                for e in es.iter().flatten() {
                    if st[*e] == -1 {
                        st[*e] = v;
                    }
                }
                changed = true;
            }
        }

        let mut uf: Vec<usize> = (0..n).collect();
        for e in 0..2 * n {
            if st[e] == 1 {
                let (a, b) = ends(e, nc);
                let (ra, rb) = (find(&mut uf, a), find(&mut uf, b));
                if ra == rb {
                    let mut size = 0;
                    for &c in cells {
                        if find(&mut uf, c) == ra {
                            size += 1;
                        }
                    }
                    if size < cells.len() {
                        return false;
                    }
                } else {
                    uf[ra] = rb;
                }
            }
        }
        let mut size = vec![0; n];
        for &c in cells {
            let r = find(&mut uf, c);
            size[r] += 1;
        }
        for e in 0..2 * n {
            if st[e] == -1 {
                let (a, b) = ends(e, nc);
                let ra = find(&mut uf, a);
                if ra == find(&mut uf, b) && size[ra] < cells.len() {
                    st[e] = 0;
                    changed = true;
                }
            }
        }

        if !changed {
            return true;
        }
    }
}

fn solve(mut st: Vec<i8>, cells: &Vec<usize>, nr: usize, nc: usize) -> Option<Vec<i8>> {
    if !propagate(&mut st, cells, nr, nc) {
        return None;
    }

    let mut best: Option<(usize, usize)> = None;
    for &c in cells {
        let es = edges_of(c, nr, nc);
        let on = es.iter().flatten().filter(|e| st[**e] == 1).count();
        let unk: Vec<usize> = es
            .iter()
            .flatten()
            .filter(|e| st[**e] == -1)
            .cloned()
            .collect();
        if unk.is_empty() {
            continue;
        }
        let score = unk.len() + if on == 1 { 0 } else { 10 };
        if best.map_or(true, |(s, _)| score < s) {
            best = Some((score, unk[0]));
        }
    }

    let e = match best {
        None => {
            let start = cells[0];
            let (mut prev, mut cur, mut len) = (usize::MAX, start, 0);
            loop {
                let next = edges_of(cur, nr, nc)
                    .iter()
                    .flatten()
                    .filter(|e| st[**e] == 1)
                    .map(|&e| {
                        let (a, b) = ends(e, nc);
                        if a == cur { b } else { a }
                    })
                    .find(|&x| x != prev)?;
                prev = cur;
                cur = next;
                len += 1;
                if cur == start {
                    break;
                }
            }
            return if len == cells.len() { Some(st) } else { None };
        }
        Some((_, e)) => e,
    };

    for v in [1, 0] {
        let mut s = st.clone();
        s[e] = v;
        if let Some(r) = solve(s, cells, nr, nc) {
            return Some(r);
        }
    }
    None
}

impl Day for D09 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let mut mobo: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
        let nrows = mobo.len();
        let ncols = mobo[0].len();
        let mut changed;

        loop {
            changed = false;

            for i in 0..nrows {
                for j in 0..ncols {
                    if let Some(m) = check_pos(&mobo, i, j) {
                        mobo[i][j] = m;
                        changed = true;
                    }
                }
            }

            if !changed {
                break;
            }
        }

        let mut total = 0;
        for i in 0..nrows {
            for j in 0..ncols {
                let base = match mobo[i][j] {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                total += base * (1 + i + 1000 * j);
            }
        }

        total
    }

    fn part2(&self, input: &String) -> usize {
        let mobo: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
        let nr = mobo.len();
        let nc = mobo[0].len();
        let n = nr * nc;

        let cells: Vec<usize> = (0..n).filter(|&c| mobo[c / nc][c % nc] != '#').collect();

        let mut st = vec![0i8; 2 * n];
        for &c in &cells {
            let (i, j) = (c / nc, c % nc);
            if j + 1 < nc && mobo[i][j + 1] != '#' {
                st[2 * c] = -1;
            }
            if i + 1 < nr && mobo[i + 1][j] != '#' {
                st[2 * c + 1] = -1;
            }
        }
        for &c in &cells {
            let dirs = match mobo[c / nc][c % nc] {
                '|' => [true, true, false, false],
                '-' => [false, false, true, true],
                'F' => [false, true, false, true],
                '7' => [false, true, true, false],
                'L' => [true, false, false, true],
                'J' => [true, false, true, false],
                _ => continue,
            };
            for (k, e) in edges_of(c, nr, nc).iter().enumerate() {
                if let Some(e) = e {
                    st[*e] = if dirs[k] { 1 } else { 0 };
                }
            }
        }

        let st = solve(st, &cells, nr, nc).expect("sin solución");

        let mut total = 0;
        for &c in &cells {
            let es = edges_of(c, nr, nc);
            let on = |k: usize| es[k].map_or(false, |e| st[e] == 1);
            let base = match (on(0), on(1), on(2), on(3)) {
                (true, true, _, _) => 2,
                (_, _, true, true) => 3,
                (false, true, false, true) => 5,
                (false, true, true, false) => 7,
                (true, false, false, true) => 11,
                _ => 13,
            };
            total += base * (1 + c / nc + 1000 * (c % nc));
        }
        total
    }
}
