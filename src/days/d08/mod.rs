use crate::days::Day;

pub struct D08;

impl Day for D08 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let mut input = input.lines();
        let seed = input.next().unwrap().split_once(":").unwrap().1.trim();
        let pass_start: usize = input
            .next()
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();
        let pass_len: usize = input
            .next()
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();
        let min_len = pass_start + pass_len;
        let mut megaseed = seed.to_string();
        let mut pos = 0;
        let mut count = 1;

        loop {
            if megaseed.len() >= min_len {
                break;
            }

            let slice: Vec<_> = megaseed[pos..pos + count].chars().rev().collect();
            megaseed.extend(slice);

            pos += 1;
            count += 1;
        }

        let pass = &megaseed[pass_start - 1..pass_start + pass_len - 1];
        println!("{:?}", pass);

        0
    }

    fn part2(&self, input: &String) -> usize {
        let mut input = input.lines();
        let seed = input.next().unwrap().split_once(":").unwrap().1.trim();
        let pass_start = input
            .next()
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .parse::<usize>()
            .unwrap()
            + 100000000000000;
        let pass_len: usize = input
            .next()
            .unwrap()
            .split_once(":")
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();
        let mut pass = String::new();

        for i in 0..pass_len {
            let mut pos = pass_start + i - 1;

            loop {
                if pos < seed.len() {
                    break;
                }

                let extra = pos - seed.len();
                let count = ((8 * extra + 1).isqrt() - 1) / 2 + 1;
                let offset = extra - count * (count - 1) / 2;
                pos = 2 * count - 2 - offset;
            }

            pass.push_str(&seed[pos..pos + 1]);
        }

        println!("{:?}", pass);

        0
    }
}
