use anyhow::Result;
use regex::Regex;
use std::path::PathBuf;
use std::{collections::HashMap, fs};

enum Instruction {
    Coord(i64, i64),
    Rel(i64, i64, String),
    Bet(String, String),
}

fn dfs(graph: &HashMap<String, Instruction>, u: &str) -> (i64, i64) {
    match graph.get(u) {
        Some(instruction) => match instruction {
            Instruction::Coord(x, y) => (*x, *y),
            Instruction::Rel(dx, dy, v) => {
                let (x, y) = dfs(graph, v);
                (x + *dx, y + *dy)
            }
            Instruction::Bet(v, w) => {
                let (vx, vy) = dfs(graph, v);
                let (wx, wy) = dfs(graph, w);
                ((vx + wx) / 2, (vy + wy) / 2)
            }
        },
        None => {
            panic!("unexpected key: {u}");
        }
    }
}

fn solve(filename: &str) -> Result<(i64, i64)> {
    let fp: PathBuf = ["examples/day07-01", filename].iter().collect();
    let content = fs::read_to_string(fp)?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();

    let mut graph = HashMap::new();
    let re_coord = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_rel = Regex::new(r"(\w+) is ([\+\-]\d+),([\+\-]\d+) from (\w+)").unwrap();
    let re_bet = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();
    for line in &lines {
        if let Some(caps) = re_coord.captures(line) {
            let u = caps[1].to_string();
            let x = caps[2].parse::<i64>().unwrap();
            let y = caps[3].parse::<i64>().unwrap();
            graph.insert(u, Instruction::Coord(x, y));
        } else if let Some(caps) = re_rel.captures(line) {
            let u = caps[1].to_string();
            let xy = [caps[2].to_string(), caps[3].to_string()]
                .iter()
                .map(|cap| cap.parse::<i64>().unwrap())
                .collect::<Vec<_>>();
            let v = caps[4].to_string();
            graph.insert(u, Instruction::Rel(xy[0], xy[1], v));
        } else if let Some(caps) = re_bet.captures(line) {
            let u = caps[1].to_string();
            let v = caps[2].to_string();
            let w = caps[3].to_string();
            graph.insert(u, Instruction::Bet(v, w));
        }
    }

    let res = dfs(&graph, "SHOVEL");
    Ok(res)
}

#[test]
fn example00() -> Result<()> {
    let res = solve("input_example00.txt").unwrap();
    assert_eq!(res, (10185, 13797));
    Ok(())
}

fn main() -> Result<()> {
    let res = solve("input.txt").unwrap();
    println!("{res:?}");
    Ok(())
}
