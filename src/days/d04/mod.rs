use crate::days::Day;

pub struct D04;

fn find_min(barcode: &str) -> usize {
    let b = barcode.trim().as_bytes();

    (1..=b.len())
        .find(|&len| {
            (0..len).all(|start| {
                let mut known = b[start..].iter().step_by(len).filter(|&&c| c != b'?');
                match known.next() {
                    Some(first) => known.all(|c| c == first),
                    None => true,
                }
            })
        })
        .unwrap_or(0)
}

impl Day for D04 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        input.lines().map(find_min).sum()
    }

    fn part2(&self, input: &String) -> usize {
        let barcode: String = input.lines().collect();
        find_min(&barcode)
    }
}
