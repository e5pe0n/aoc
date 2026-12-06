use anyhow::Result;
use regex::Regex;
use std::{
    collections::{HashMap, VecDeque},
    fs,
};

#[test]
fn example00() -> Result<()> {
    let content = fs::read_to_string("examples/day06-01/input_example00.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let expected = lines.last().unwrap().parse::<usize>().unwrap();
    let res = solve(
        &lines
            .iter()
            .take(lines.len() - 1)
            .map(|s| *s)
            .collect::<Vec<_>>(),
    );
    assert_eq!(res, expected);
    Ok(())
}

fn solve(lines: &[&str]) -> usize {
    let mut graph = HashMap::new();
    let re = Regex::new(r"\d+").unwrap();
    for line in lines.iter() {
        let ns = re
            .find_iter(line)
            .map(|m| m.as_str().parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        let u = ns[0];
        let vs = ns.into_iter().skip(1).collect::<Vec<_>>();
        graph.entry(u).or_insert(vec![]).extend(vs.clone());
        for v in vs {
            graph.entry(v).or_insert(vec![]).push(u);
        }
    }

    let us = graph
        .iter()
        .filter(|(_, vs)| vs.len() == 2)
        .map(|(u, _)| *u)
        .collect::<Vec<_>>();
    let mut dss = vec![];
    for u in &us {
        let mut ds = HashMap::new();
        let mut qs = VecDeque::from([(*u, 0usize)]);
        while !qs.is_empty() {
            let (u, d) = qs.pop_front().unwrap();
            let dist = ds.get(&u);
            if let Some(dist) = dist
                && dist <= &d
            {
                continue;
            }
            ds.insert(u, d);
            for v in graph.get(&u).unwrap().iter() {
                qs.push_back((*v, d + 1));
            }
        }
        dss.push(ds);
    }

    let mid = dss[0].values().max().unwrap() / 2;
    let mid_dss = dss
        .iter()
        .map(|ds| {
            ds.iter()
                .filter(|(_, d)| d == &&mid)
                .collect::<HashMap<_, _>>()
        })
        .collect::<Vec<_>>();
    let mut res = 0;
    for (u0, _) in &mid_dss[0] {
        for (u1, _) in &mid_dss[1] {
            for (u2, _) in &mid_dss[2] {
                for (u3, _) in &mid_dss[3] {
                    if u0 == u1 && u1 == u2 && u2 == u3 {
                        res = **u0;
                    }
                }
            }
        }
    }
    res
}

fn main() -> Result<()> {
    let content = fs::read_to_string("examples/day06-01/input.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();

    let res = solve(&lines);

    println!("{res}");
    Ok(())
}
