use std::io::BufRead;

use crate::util::file::{read_lines, reader};

pub fn first() -> usize {
    let codes = read_lines("./src/d04/input.txt").unwrap();
    let mut cost = 0;

    for code in codes {
        'chunk: for i in 1..=code.len() {
            let mut span: Vec<char> = code.chars().take(i).collect::<String>().chars().collect();

            for j in 1..code.len().div_ceil(i) {
                let mut comp: String = code.chars().skip(j * i).take(i).collect();
                comp.extend(std::iter::repeat('?').take(i.saturating_sub(comp.len())));

                let comp: Vec<char> = comp.chars().collect();

                for k in 0..i {
                    if span[k] == '?' {
                        span[k] = comp[k]
                    } else if comp[k] != '?' && span[k] != comp[k] {
                        continue 'chunk;
                    }
                }
            }

            cost += i;
            break;
        }
    }

    cost
}

pub fn second() -> usize {
    let code: String = reader("./src/d04/input.txt").lines().flatten().collect();

    let mut cost = 0;

    'chunk: for i in 1..=code.len() {
        let mut span: Vec<char> = code.chars().take(i).collect::<String>().chars().collect();

        for j in 1..code.len().div_ceil(i) {
            let mut comp: String = code.chars().skip(j * i).take(i).collect();
            comp.extend(std::iter::repeat('?').take(i.saturating_sub(comp.len())));

            let comp: Vec<char> = comp.chars().collect();

            for k in 0..i {
                if span[k] == '?' {
                    span[k] = comp[k]
                } else if comp[k] != '?' && span[k] != comp[k] {
                    continue 'chunk;
                }
            }
        }

        cost += i;
        break;
    }

    cost
}
