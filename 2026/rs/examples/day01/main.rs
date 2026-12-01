use anyhow::Error;
use std::{collections::HashMap, fs};

fn main() -> Result<(), Error> {
    let content = fs::read_to_string("examples/day01/input.txt")?;
    let ids = content
        .trim()
        .split("\n")
        .map(|v| v.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let mut counter = HashMap::new();
    for id in ids {
        counter.entry(id).and_modify(|n| *n += 1).or_insert(1i64);
    }
    let mut counter = counter.iter().collect::<Vec<_>>();
    counter.sort_by_key(|k| -k.1);
    let top3 = counter.iter().take(3).map(|v| v.0).collect::<Vec<_>>();
    let res1 = top3.iter().fold(1, |acc, v| acc * **v);

    let least3 = counter
        .iter()
        .rev()
        .take(3)
        .map(|v| v.0)
        .collect::<Vec<_>>();
    let res2 = least3.iter().fold(1, |acc, v| acc * **v);

    println!("{res1:?}");
    println!("{res2:?}");
    Ok(())
}
