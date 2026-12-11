use crate::days::Day;

pub struct D11;

#[derive(Debug)]
struct Ins {
    target: isize,
    dest: isize,
    branch: Option<(bool, isize)>, // is less
}

impl Day for D11 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let mut acc = 2026isize;

        for row in input.lines() {
            let tokens: Vec<&str> = row.split_whitespace().collect();
            let mut target: isize = if tokens[2] == "acc" {
                acc
            } else {
                tokens[2].parse().unwrap()
            };
            let mut m: isize = if tokens[4] == "acc" {
                acc
            } else {
                tokens[4].parse().unwrap()
            };
            if tokens[3] == "-" {
                m *= -1;
            };

            if tokens.len() > 5 {
                let n: isize = tokens[8].parse().unwrap();

                if tokens[7] == "<" && acc < n {
                    target += m;
                    acc = target;
                } else if tokens[7] == ">" && acc > n {
                    target += m;
                    acc = target;
                }
            } else {
                target += m;
                acc = target;
            }
        }

        println!("{acc}");
        0
    }

    fn part2(&self, input: &String) -> usize {
        let mut inst: Vec<Ins> = vec![];

        for row in input.lines() {
            let tokens: Vec<&str> = row.split_whitespace().collect();
            let neg = tokens[3] == "-";
            let mut ins = Ins {
                target: tokens[if neg { 2 } else { 4 }].parse().unwrap(),
                dest: if neg { -1 } else { 1 },
                branch: None,
            };

            if tokens.len() > 5 {
                let n: isize = tokens[8].parse().unwrap();
                ins.branch = Some((tokens[7] == "<", n));
            }
            inst.push(ins);
        }
        inst.reverse();

        let mut set = vec![(2026isize, 2026isize)];
        for o in &inst {
            let mut prev = vec![];
            for &(lo, hi) in &set {
                let (min, max) = match o.branch {
                    Some((true, n)) => (isize::MIN, n - 1),
                    Some((false, n)) => (n + 1, isize::MAX),
                    None => (isize::MIN, isize::MAX),
                };
                let (a, b) = if o.dest == 1 {
                    (lo - o.target, hi - o.target)
                } else {
                    (o.target - hi, o.target - lo)
                };
                prev.push((a.max(min), b.min(max)));

                match o.branch {
                    Some((true, n)) => prev.push((lo.max(n), hi)),
                    Some((false, n)) => prev.push((lo, hi.min(n))),
                    None => {}
                }
            }
            prev.retain(|(lo, hi)| lo <= hi);
            prev.sort();

            set.clear();
            for (lo, hi) in prev {
                match set.last_mut() {
                    Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
                    _ => set.push((lo, hi)),
                }
            }
        }

        let total: isize = set.iter().map(|(lo, hi)| hi - lo + 1).sum();
        println!("{total}");
        0
    }
}
