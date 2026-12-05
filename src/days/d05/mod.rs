use std::collections::HashSet;

use crate::days::Day;

pub struct D05;

fn apply(display: usize, btn: &[char]) -> usize {
    let len = btn.len();

    match len {
        1 => {
            let n = btn[0].to_digit(10).unwrap() as usize;

            if display == 0 { n } else { display * 10 + n }
        }

        2 => {
            let n = btn[1].to_digit(10).unwrap() as usize;

            match btn[0] {
                '*' => display * n,
                '/' => display / n,
                _ => display,
            }
        }

        3 => {
            if btn == ['o', 'c', 't'] {
                format!("{:o}", display).parse().unwrap()
            } else {
                display
            }
        }

        4 => {
            if btn[1..=2] == ['-', '>'] {
                let from = btn[0].to_string();
                let to = btn[3].to_string();

                display.to_string().replace(&from, &to).parse().unwrap()
            } else if btn == ['b', 'k', 's', 'p'] {
                display / 10
            } else {
                display
            }
        }

        _ => display,
    }
}

fn apply2(display: usize, btn: &[char]) -> usize {
    let len = btn.len();

    let d = match len {
        1 => {
            let n = btn[0].to_digit(10).unwrap() as usize;

            if display == 0 { n } else { display * 10 + n }
        }

        2 => {
            let n = btn[1].to_digit(10).unwrap() as usize;

            match btn[0] {
                '*' => display * n,
                '/' => display / n,
                _ => display,
            }
        }

        3 => {
            if btn == ['o', 'c', 't'] {
                format!("{:o}", display).parse().unwrap()
            } else {
                display
            }
        }

        4 => {
            if btn[1..=2] == ['-', '>'] {
                let from = btn[0].to_string();
                let to = btn[3].to_string();

                display.to_string().replace(&from, &to).parse().unwrap()
            } else if btn == ['b', 'k', 's', 'p'] {
                display / 10
            } else {
                display
            }
        }

        _ => display,
    };

    if d > 9999 { display } else { d }
}

impl Day for D05 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let btns: Vec<Vec<char>> = input
            .split_whitespace()
            .map(|b| {
                let mut it = b.chars();
                it.next();
                it.next_back();
                it.collect()
            })
            .collect();
        let mut reachable = HashSet::from([0usize]);
        let mut current = HashSet::from([0usize]);

        for _ in 0..3 {
            let mut next = HashSet::new();

            for &value in &current {
                for button in &btns {
                    next.insert(apply(value, button));
                }
            }

            reachable.extend(&next);
            current = next;
        }

        reachable.iter().sum()
    }

    fn part2(&self, input: &String) -> usize {
        let btns: Vec<Vec<char>> = input
            .split_whitespace()
            .map(|b| {
                let mut it = b.chars();
                it.next();
                it.next_back();
                it.collect()
            })
            .collect();
        let mut reachable = HashSet::from([0usize]);
        let mut current = HashSet::from([0usize]);

        for _ in 0.. {
            let mut next = HashSet::new();

            for &value in &current {
                for button in &btns {
                    next.insert(apply2(value, button));
                }
            }

            let old_size = reachable.len();
            reachable.extend(&next);
            if old_size == reachable.len() {
                break;
            }
            current = next;
        }

        reachable.iter().sum()
    }
}
