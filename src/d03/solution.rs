use std::cmp::min;

use crate::util::file::read_lines;

pub fn first() -> i32 {
    let map = read_lines("./src/d03/input.txt").unwrap();

    let map: Vec<_> = map.iter().map(|s| s.chars().collect::<Vec<_>>()).collect();

    let width = map[0].len();
    let height = map.len();

    let mut squares = 0;

    for i in 0..(height - 1) {
        for j in 0..(width - 1) {
            if map[i][j] == '#' {
                for d in 1..(width - j) {
                    if map[i][j + d] == '#'
                        && ((i + d) < height)
                        && map[i + d][j] == '#'
                        && map[i + d][j + d] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

pub fn second() -> i32 {
    let map = read_lines("./src/d03/input.txt").unwrap();

    let map: Vec<_> = map.iter().map(|s| s.chars().collect::<Vec<_>>()).collect();

    let width = map[0].len() as i32;
    let height = map.len() as i32;

    let mut squares = 0;

    for i in 0..(height - 1) {
        for j in 0..(width - 1) {
            if map[i as usize][j as usize] == '#' {
                for dh in 0..(min(height - i, j + 1)) {
                    for dw in 1..(min(width - j, height - i)) {
                        if map[(i + dh) as usize][(j + dw) as usize] == '#'
                            && ((i + dh + dw) < height)
                            && map[(i + dh + dw) as usize][(j + dw - dh) as usize] == '#'
                            && map[(i + dw) as usize][(j - dh) as usize] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}
