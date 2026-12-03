use crate::days::Day;

pub struct D03;

use std::collections::HashSet;

fn find_rot_squares(map: &Vec<Vec<char>>) -> usize {
    let rows = map.len();
    let cols = map[0].len();

    let mut squares: HashSet<Vec<(usize, usize)>> = HashSet::new();

    for i1 in 0..rows {
        for j1 in 0..cols {
            if map[i1][j1] != '#' {
                continue;
            }

            for i2 in 0..rows {
                for j2 in 0..cols {
                    if map[i2][j2] != '#' {
                        continue;
                    }

                    if (i1, j1) >= (i2, j2) {
                        continue;
                    }

                    let di = i2 as isize - i1 as isize;
                    let dj = j2 as isize - j1 as isize;

                    for (ri, rj) in [(-dj, di), (dj, -di)] {
                        let p3 = (i1 as isize + ri, j1 as isize + rj);
                        let p4 = (i2 as isize + ri, j2 as isize + rj);

                        if p3.0 < 0
                            || p3.0 >= rows as isize
                            || p3.1 < 0
                            || p3.1 >= cols as isize
                            || p4.0 < 0
                            || p4.0 >= rows as isize
                            || p4.1 < 0
                            || p4.1 >= cols as isize
                        {
                            continue;
                        }

                        let p3 = (p3.0 as usize, p3.1 as usize);
                        let p4 = (p4.0 as usize, p4.1 as usize);

                        if map[p3.0][p3.1] != '#' || map[p4.0][p4.1] != '#' {
                            continue;
                        }

                        let mut square = vec![(i1, j1), (i2, j2), p3, p4];

                        square.sort_unstable();

                        squares.insert(square);
                    }
                }
            }
        }
    }

    squares.len()
}

fn find_squares_from_corner(map: &Vec<Vec<char>>, start_i: usize, start_j: usize) -> usize {
    let mut i = start_i;
    let mut j = start_j;
    let mut found = 0usize;

    loop {
        i += 1;
        j += 1;

        if i == map.len() || j == map[0].len() {
            break;
        }

        if map[i][start_j] == '#' && map[start_i][j] == '#' && map[i][j] == '#' {
            found += 1;
        }
    }

    found
}

impl Day for D03 {
    fn problem(&self) -> &'static str {
        include_str!("problem.txt")
    }

    fn input(&self) -> &'static str {
        include_str!("input.txt")
    }

    fn part1(&self, input: &String) -> usize {
        let map: Vec<Vec<_>> = input.lines().map(|r| r.chars().collect()).collect();
        let mut squares = 0usize;

        for i in 0..map.len() {
            for j in 0..map[0].len() {
                if map[i][j] == '#' {
                    squares += find_squares_from_corner(&map, i, j);
                }
            }
        }

        squares
    }

    fn part2(&self, input: &String) -> usize {
        let map: Vec<Vec<_>> = input.lines().map(|r| r.chars().collect()).collect();

        find_rot_squares(&map)
    }
}
