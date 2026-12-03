use std::collections::HashMap;

use crate::util::file::read_lines;

pub fn first() {
    let input = read_lines("./src/d01/input.txt");
    let mut count = HashMap::new();

    for id in input.unwrap() {
        let num = id.parse::<u32>().unwrap();

        *count.entry(num).or_insert(0) += 1; //stack overflow is still alive!
    }

    let mut count_vec: Vec<_> = count.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    println!("{}", count_vec[0].0 * count_vec[1].0 * count_vec[2].0);
}

pub fn second() {
    let input = read_lines("./src/d01/input.txt");
    let mut count = HashMap::new();

    for id in input.unwrap() {
        let num = id.parse::<u32>().unwrap();
        *count.entry(num).or_insert(0) += 1;
    }

    let mut count_vec: Vec<_> = count.iter().collect();
    count_vec.sort_by(|a, b| a.1.cmp(b.1));

    println!("{}", count_vec[0].0 * count_vec[1].0 * count_vec[2].0);
}
