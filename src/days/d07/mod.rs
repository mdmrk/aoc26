use std::collections::{HashMap, VecDeque};

use crate::days::Day;

pub struct D07;

#[derive(Debug, Clone)]
enum Instruction {
    Between {
        target: String,
        from: String,
        to: String,
    },
    Absolute {
        target: String,
        x: isize,
        y: isize,
    },
    Relative {
        target: String,
        x: isize,
        y: isize,
        from: String,
    },
}

fn parse(input: &String) -> VecDeque<Instruction> {
    let input: Vec<_> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut instructions: VecDeque<Instruction> = VecDeque::new();

    for line in input {
        let splitted: Vec<_> = line.split_whitespace().collect();

        if line.contains(" at ") {
            let (x, y) = splitted[3].split_once(",").unwrap();
            instructions.push_back(Instruction::Absolute {
                target: splitted[0].to_owned(),
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            });
        } else if line.contains(" from ") {
            let (x, y) = splitted[2].split_once(",").unwrap();
            let target = splitted[0];
            let from = splitted[4];

            instructions.push_back(Instruction::Relative {
                target: target.to_owned(),
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
                from: from.to_owned(),
            });
        } else if line.contains(" between ") {
            let target = splitted[0];
            let from = splitted[3];
            let to = splitted[5];

            instructions.push_back(Instruction::Between {
                target: target.to_owned(),
                from: from.to_owned(),
                to: to.to_owned(),
            });
        } else {
            unreachable!();
        }
    }

    instructions
}

type Row = (HashMap<String, f64>, f64, f64);

fn reduce(
    mut row: Row,
    pivots: &HashMap<String, Row>,
    order: &HashMap<String, usize>,
    skip: &str,
) -> Row {
    row.0.retain(|_, k| k.abs() > 1e-9);
    loop {
        let next = row
            .0
            .keys()
            .filter(|v| v.as_str() != skip && pivots.contains_key(v.as_str()))
            .min_by_key(|v| order[v.as_str()])
            .cloned();
        let Some(p) = next else { return row };
        let f = row.0[&p];
        let (pc, px, py) = &pivots[&p];
        for (v, k) in pc {
            *row.0.entry(v.clone()).or_insert(0.0) -= f * k;
        }
        row.1 -= f * px;
        row.2 -= f * py;
        row.0.retain(|_, k| k.abs() > 1e-9);
    }
}

fn solve(instructions: &VecDeque<Instruction>, goal: &str) -> (isize, isize) {
    let mut pivots: HashMap<String, Row> = HashMap::new();
    let mut order: HashMap<String, usize> = HashMap::new();

    for ins in instructions {
        let mut c: HashMap<String, f64> = HashMap::new();
        let (rx, ry) = match ins {
            Instruction::Absolute { target, x, y } => {
                *c.entry(target.clone()).or_insert(0.0) += 1.0;
                (*x as f64, *y as f64)
            }
            Instruction::Relative { target, x, y, from } => {
                *c.entry(target.clone()).or_insert(0.0) += 1.0;
                *c.entry(from.clone()).or_insert(0.0) -= 1.0;
                (*x as f64, *y as f64)
            }
            Instruction::Between { target, from, to } => {
                *c.entry(target.clone()).or_insert(0.0) += 2.0;
                *c.entry(from.clone()).or_insert(0.0) -= 1.0;
                *c.entry(to.clone()).or_insert(0.0) -= 1.0;
                (0.0, 0.0)
            }
        };
        let (c, rx, ry) = reduce((c, rx, ry), &pivots, &order, "");
        if c.is_empty() {
            continue;
        }
        let p = c
            .keys()
            .find(|v| v.as_str() != goal)
            .or_else(|| c.keys().next())
            .unwrap()
            .clone();
        let k = c[&p];
        let c: HashMap<String, f64> = c.into_iter().map(|(v, x)| (v, x / k)).collect();
        order.insert(p.clone(), order.len());
        pivots.insert(p, (c, rx / k, ry / k));
    }

    let row = pivots
        .get(goal)
        .unwrap_or_else(|| panic!("{goal} no está determinada"))
        .clone();
    let (c, rx, ry) = reduce(row, &pivots, &order, goal);
    assert!(
        c.len() == 1 && c.contains_key(goal),
        "{goal} depende de: {:?}",
        c.keys()
    );
    (rx.round() as isize, ry.round() as isize)
}

impl Day for D07 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let mut locations: HashMap<String, (isize, isize)> = HashMap::new();
        let mut instructions = parse(input);

        while let Some(i) = instructions.pop_front() {
            let keys: Vec<&String> = locations.keys().collect();

            if keys.contains(&&"SHOVEL".to_string()) {
                break;
            }

            match i {
                Instruction::Absolute { target, x, y } => {
                    locations.insert(target, (x, y));
                }
                Instruction::Between {
                    ref target,
                    ref from,
                    ref to,
                } => {
                    if !keys.contains(&&from) || !keys.contains(&&to) {
                        instructions.push_back(i);
                    } else {
                        let from = locations.get(from).unwrap();
                        let to = locations.get(to).unwrap();
                        let dest = ((to.0 + from.0) / 2, (to.1 + from.1) / 2);
                        locations.insert(target.clone(), dest);
                    }
                }
                Instruction::Relative {
                    ref target,
                    x,
                    y,
                    ref from,
                } => {
                    if !keys.contains(&&from) {
                        instructions.push_back(i);
                    } else {
                        let from = locations.get(from).unwrap();
                        let dest = (from.0 + x, from.1 + y);
                        locations.insert(target.clone(), dest);
                    }
                }
            };
        }

        let loc = locations.get("SHOVEL").unwrap();
        println!("{},{}", loc.0, loc.1);
        loc.0 as usize
    }

    fn part2(&self, input: &String) -> usize {
        let loc = solve(&parse(input), "X");
        println!("{},{}", loc.0, loc.1);
        loc.0 as usize
    }
}
