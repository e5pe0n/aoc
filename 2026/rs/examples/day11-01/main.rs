use anyhow::Result;
use regex::Regex;
use std::fs;
use std::path::PathBuf;

fn solve(filename: &str) -> Result<i64> {
    let fp: PathBuf = ["examples/day11-01", filename].iter().collect();
    let content = fs::read_to_string(fp)?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();

    let re_acc_add = Regex::new(r"acc = acc \+ ([\-0-9]+)").unwrap();
    let re_acc_sub = Regex::new(r"acc = ([\-0-9]+) - acc").unwrap();
    let re_if_lt = Regex::new(r"if acc < ([\-0-9]+)").unwrap();
    let re_if_gt = Regex::new(r"if acc > ([\-0-9]+)").unwrap();

    let mut acc = 2026;
    for line in lines {
        if let Some(caps) = re_acc_add.captures(line) {
            let x = caps[1].parse::<i64>().unwrap();
            if let Some(caps) = re_if_gt.captures(line) {
                let y = caps[1].parse::<i64>().unwrap();
                if acc > y {
                    acc += x;
                }
            } else if let Some(caps) = re_if_lt.captures(line) {
                let y = caps[1].parse::<i64>().unwrap();
                if acc < y {
                    acc += x;
                }
            } else {
                acc += x;
            }
        } else if let Some(caps) = re_acc_sub.captures(line) {
            let x = caps[1].parse::<i64>().unwrap();
            if let Some(caps) = re_if_gt.captures(line) {
                let y = caps[1].parse::<i64>().unwrap();
                if acc > y {
                    acc = x - acc;
                }
            } else if let Some(caps) = re_if_lt.captures(line) {
                let y = caps[1].parse::<i64>().unwrap();
                if acc < y {
                    acc = x - acc;
                }
            } else {
                acc = x - acc;
            }
        }
    }

    Ok(acc)
}

#[test]
fn example00() -> Result<()> {
    let res = solve("input_example00.txt").unwrap();
    assert_eq!(res, 3545);
    Ok(())
}

fn main() -> Result<()> {
    let res = solve("input.txt").unwrap();
    println!("{res}");
    Ok(())
}
