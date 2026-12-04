use std::io::BufRead;

use crate::util::file::{read_lines, reader};

pub fn first() -> usize {
    let codes = read_lines("./src/d04/input.txt").unwrap();
    let mut cost = 0;

    for code in codes {
        for i in 1..=code.len() {
            let mut span: Vec<char> = code.chars().take(i).collect::<String>().chars().collect();
            let mut wrong = false;

            for j in 1..code.len().div_ceil(i) {
                let mut comp: String = code.chars().skip(j * i).take(i).collect();
                comp.extend(std::iter::repeat('?').take(i.saturating_sub(comp.len())));

                let comp: Vec<char> = comp.chars().collect();

                for k in 0..i {
                    if span[k] == '?' {
                        span[k] = comp[k]
                    } else if comp[k] != '?' && span[k] != comp[k] {
                        wrong = true;
                        break;
                    }
                }

                if wrong {
                    break;
                }
            }

            if !wrong {
                cost += i;
                break;
            }
        }
    }

    //7260

    cost
}

pub fn second() -> usize {
    let code: String = reader("./src/d04/input.txt").lines().flatten().collect();

    let mut cost = 0;

    for i in 1..=code.len() {
        let mut span: Vec<char> = code.chars().take(i).collect::<String>().chars().collect();
        let mut wrong = false;

        for j in 1..code.len().div_ceil(i) {
            let mut comp: String = code.chars().skip(j * i).take(i).collect();
            comp.extend(std::iter::repeat('?').take(i.saturating_sub(comp.len())));

            let comp: Vec<char> = comp.chars().collect();

            for k in 0..i {
                if span[k] == '?' {
                    span[k] = comp[k]
                } else if comp[k] != '?' && span[k] != comp[k] {
                    wrong = true;
                    break;
                }
            }

            if wrong {
                break;
            }
        }

        if !wrong {
            cost += i;
            break;
        }
    }

    cost
}

// let mut pos = code.chars().enumerate().fold(vec![], |mut acc, (i, val)| {
//     if val != '?' {
//         acc.push((i, val));
//     }
//     acc
// });
// pos.sort_by_key(|(_, c)| *c);

// if pos.is_empty() || pos.iter().filter(|(_, c)| c != &pos[0].1).count() == 0 {
//     cost += 1;
// }

// for span in 0..pos.len() {
//     for
// }

// println!("{:?}", pos);

// 8001-1597
