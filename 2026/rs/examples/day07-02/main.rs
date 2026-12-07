use anyhow::Result;
use regex::Regex;
use std::collections::HashSet;
use std::path::PathBuf;
use std::{collections::HashMap, fs};

#[derive(Debug)]
enum Instruction {
    Coord(i64, i64),
    Rel(i64, i64, String),
    Bet(String, String),
    Edge(String, String),
}

fn dfs(
    graph: &HashMap<String, Vec<Instruction>>,
    used: &mut HashSet<String>,
    u: &str,
) -> Option<(i64, i64)> {
    let instructions = graph.get(u).unwrap();
    println!("{u}, {instructions:?}");
    if let Some(coord) = instructions
        .iter()
        .find_map(|instruction| match instruction {
            Instruction::Coord(x, y) => Some((*x, *y)),
            _ => None,
        })
    {
        return Some(coord);
    }

    if used.contains(u) {
        return None;
    }

    let mut res = None;
    used.insert(u.to_string());
    for instruction in instructions {
        if let Some((x, y)) = matcher(instruction, graph, used) {
            res = Some((x, y));
            break;
        }
    }
    used.remove(u);
    res
}

fn matcher(
    instruction: &Instruction,
    graph: &HashMap<String, Vec<Instruction>>,
    used: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    match instruction {
        Instruction::Coord(x, y) => Some((*x, *y)),
        Instruction::Rel(dx, dy, v) => {
            let (x, y) = dfs(graph, used, v)?;
            Some((x + *dx, y + *dy))
        }
        Instruction::Bet(v, w) => {
            let (vx, vy) = dfs(graph, used, v)?;
            let (wx, wy) = dfs(graph, used, w)?;
            Some(((vx + wx) / 2, (vy + wy) / 2))
        }
        Instruction::Edge(v, w) => {
            let (vx, vy) = dfs(graph, used, v)?;
            let (wx, wy) = dfs(graph, used, w)?;
            Some((2 * vx - wx, 2 * vy - wy))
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
            graph
                .entry(u)
                .or_insert(vec![])
                .push(Instruction::Coord(x, y));
        } else if let Some(caps) = re_rel.captures(line) {
            let u = caps[1].to_string();
            let xy = [caps[2].to_string(), caps[3].to_string()]
                .iter()
                .map(|cap| cap.parse::<i64>().unwrap())
                .collect::<Vec<_>>();
            let v = caps[4].to_string();
            graph
                .entry(u.clone())
                .or_insert(vec![])
                .push(Instruction::Rel(xy[0], xy[1], v.clone()));
            graph
                .entry(v)
                .or_insert(vec![])
                .push(Instruction::Rel(-xy[0], -xy[1], u))
        } else if let Some(caps) = re_bet.captures(line) {
            let u = caps[1].to_string();
            let v = caps[2].to_string();
            let w = caps[3].to_string();
            graph
                .entry(u.clone())
                .or_insert(vec![])
                .push(Instruction::Bet(v.clone(), w.clone()));
            graph
                .entry(v.clone())
                .or_insert(vec![])
                .push(Instruction::Edge(u.clone(), w.clone()));
            graph
                .entry(w)
                .or_insert(vec![])
                .push(Instruction::Edge(u, v));
        }
    }

    let mut used: HashSet<String> = HashSet::new();

    let res = dfs(&graph, &mut used, "X");
    Ok(res.unwrap())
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
