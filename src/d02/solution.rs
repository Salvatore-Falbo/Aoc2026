use std::collections::HashMap;

use crate::util::file::read;

pub fn first() {
    let seq = ['r', 'o', 'y', 'g', 'b', 'v'];
    let program = read("./src/d02/input.txt");
    let mut now = 0;
    let mut steps = 0;

    for ins in program.chars() {
        if ins == seq[now] {
            steps += 6;
        } else {
            let mut i = 1;

            while (seq[(i + now) % 6] != ins) {
                i += 1;
            }

            steps += i;
            now = (i + now) % 6;
        }
    }

    println!("{}", steps)
}

pub fn second() {
    let seq = ['r', 'v', 'b', 'g', 'y', 'o'];
    let program = read("./src/d02/input.txt");
    let mut steps = 0;
    let mut off = 0;

    let mut count = HashMap::new();

    for ins in program.chars() {
        *count.entry(ins).or_insert(0) += 1;
    }

    steps = count.get(&'r').unwrap_or(&0) * 6;
    for i in 1..6 {
        off += 1;
        if count.contains_key(&seq[i]) {
            steps += 6 - off + (count.get(&seq[i]).unwrap_or(&1) - 1) * 6;
            off = 0;
        }
    }

    println!("{}", steps);
}
