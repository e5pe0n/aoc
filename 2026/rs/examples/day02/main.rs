use anyhow::Error;
use std::{collections::HashMap, fs};

// fn main() -> Result<(), Error> {
//     let content = fs::read_to_string("examples/day02/input.txt")?;
//     let program = content.trim().chars().collect::<Vec<_>>();
//     let mut distances = vec![vec![0; 6]; 6];
//     for i in 0..6 {
//         for j in 0..6 {
//             distances[i][j] = {
//                 let d = (j as i64 - i as i64 + 6) % 6;
//                 if d == 0 { 6 } else { d }
//             }
//         }
//     }
//     let mut res = 0;
//     let mut cur = 0;
//     for c in program.iter() {
//         let next = match c {
//             'r' => 0,
//             'o' => 1,
//             'y' => 2,
//             'g' => 3,
//             'b' => 4,
//             'v' => 5,
//             _ => panic!("unknown char: {c}"),
//         };
//         res += distances[cur][next];
//         cur = next;
//     }
//     println!("{distances:?}");
//     println!("{res}");
//     Ok(())
// }

fn main() -> Result<(), Error> {
    let content = fs::read_to_string("examples/day02/input.txt")?;
    let program = content.trim().chars().collect::<Vec<_>>();
    let mut counts = vec![0; 6];
    for c in program.iter() {
        let next = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unknown char: {c}"),
        };
        counts[next] += 1;
    }
    let mut res = 0;
    let mut stack = vec![0];
    while !stack.is_empty() {
        let u = stack.pop().unwrap();
        res += counts[u] * 6;
        counts[u] = 0;
        for i in 1..6 {
            let v = ((u as i64 - i as i64 + 6) % 6) as usize;
            if counts[v] > 0 {
                res += (v as i64 - u as i64 + 6) % 6;
                counts[v] -= 1;
                stack.push(v);
                break;
            }
        }
    }
    println!("{res}");
    Ok(())
}

// 12 4 6 4 6
