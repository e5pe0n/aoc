use anyhow::Result;
use std::fs;
use std::path::PathBuf;

fn solve(filename: &str) -> Result<String> {
    let fp: PathBuf = ["examples/day08-01", filename].iter().collect();
    let content = fs::read_to_string(fp)?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let seed = lines[0].split_once(':').unwrap().1.trim().to_string();
    let [start, length] = [lines[1], lines[2]].map(|s| {
        s.split_once(':')
            .unwrap()
            .1
            .trim()
            .parse::<usize>()
            .unwrap()
    });
    let start = start - 1;

    let mut curr = seed.chars().collect::<Vec<_>>();
    let mut i = 0;
    while curr.len() < start + length {
        let d = curr[i..2 * i + 1].iter().rev().copied().collect::<Vec<_>>();
        curr.extend(d);
        i += 1;
    }
    let res = String::from_iter(curr[start..start + length].iter());
    Ok(res)
}

#[test]
fn example00() -> Result<()> {
    let res = solve("input_example00.txt").unwrap();
    assert_eq!(res, String::from("dceacbed"));
    Ok(())
}

fn main() -> Result<()> {
    let res = solve("input.txt").unwrap();
    println!("{res:?}");
    Ok(())
}
