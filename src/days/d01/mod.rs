use std::collections::HashMap;

use crate::days::Day;

pub struct D01;

impl Day for D01 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }
    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }
    fn part1(&self, input: &String) -> usize {
        let mut count: HashMap<usize, usize> = HashMap::new();
        let ids = input.lines().map(|n| n.parse::<usize>().unwrap());
        for id in ids {
            *count.entry(id).or_insert(0usize) += 1;
        }
        let mut sorted: Vec<_> = count.iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(a.1));
        sorted[0].0 * sorted[1].0 * sorted[2].0
    }
    fn part2(&self, input: &String) -> usize {
        let mut count: HashMap<usize, usize> = HashMap::new();
        let ids = input.lines().map(|n| n.parse::<usize>().unwrap());
        for id in ids {
            *count.entry(id).or_insert(0usize) += 1;
        }
        let mut sorted: Vec<_> = count.iter().collect();
        sorted.sort_by(|a, b| a.1.cmp(b.1));
        sorted[0].0 * sorted[1].0 * sorted[2].0
    }
}
