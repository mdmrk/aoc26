use crate::days::Day;

pub struct D02;

fn distance(c1: char, c2: char) -> usize {
    let mut w = "roygbv".chars().cycle().peekable();
    let mut d = 0usize;

    loop {
        if c1 == *w.peek().unwrap() {
            break;
        }
        w.next();
    }
    loop {
        w.next();
        d += 1;
        if c2 == *w.peek().unwrap() {
            break;
        }
    }
    d
}

impl Day for D02 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let mut result = 0usize;
        let mut program = input.lines().next().unwrap().trim().chars();
        let mut i = 0usize;
        let waypoints: Vec<char> = "roygbv".chars().collect();
        while let Some(c) = program.next() {
            loop {
                result += 1;
                i += 1;
                i %= waypoints.len();
                if c == waypoints[i] {
                    break;
                }
            }
        }
        result
    }

    fn part2(&self, input: &String) -> usize {
        let mut result = 0usize;
        let mut program: Vec<char> = input.lines().next().unwrap().trim().chars().collect();
        let mut cur = 'r';

        for j in 0..program.len() {
            let rem = &program[j..];
            let mut waypoints: Vec<(char, usize)> =
                "roygbv".chars().map(|w| (w, distance(cur, w))).collect();
            waypoints.sort_by(|a, b| b.1.cmp(&a.1));

            for w in waypoints {
                if let Some(p) = rem.iter().position(|&f| f == w.0) {
                    program.swap(j + p, j);
                    result += w.1;
                    cur = w.0;
                    break;
                }
            }
        }
        result
    }
}
