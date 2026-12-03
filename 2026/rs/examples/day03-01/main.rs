use anyhow::Result;
use std::{fs, path::PathBuf};

fn read_example(filename: &str) -> Result<(Vec<Vec<char>>, i64)> {
    let fp: PathBuf = ["examples", "day03-01", filename].iter().collect();
    let content = fs::read_to_string(fp)?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let m = lines
        .iter()
        .take(lines.len() - 1)
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let count = lines.last().unwrap().parse::<i64>().unwrap();
    Ok((m, count))
}

fn solve(m: Vec<Vec<char>>) -> i64 {
    let mut res = 0;
    for i in 0..m.len() - 1 {
        for j in 0..m.len() - 1 {
            for k in 1..m.len() {
                if i + k < m.len() && j + k < m.len() {
                    if m[i][j] == '#'
                        && m[i + k][j] == '#'
                        && m[i][j + k] == '#'
                        && m[i + k][j + k] == '#'
                    {
                        res += 1;
                    }
                }
            }
        }
    }
    res
}

fn main() -> Result<()> {
    let content = fs::read_to_string("examples/day03-01/input.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let m = lines
        .iter()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let res = solve(m);
    println!("{res}");
    Ok(())
}

#[test]
fn example00() -> Result<()> {
    let (m, count) = read_example("input_example00.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example01() -> Result<()> {
    let (m, count) = read_example("input_example01.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example02() -> Result<()> {
    let (m, count) = read_example("input_example02.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example03() -> Result<()> {
    let (m, count) = read_example("input_example03.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example04() -> Result<()> {
    let (m, count) = read_example("input_example04.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example05() -> Result<()> {
    let (m, count) = read_example("input_example05.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example06() -> Result<()> {
    let (m, count) = read_example("input_example06.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example07() -> Result<()> {
    let (m, count) = read_example("input_example07.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example08() -> Result<()> {
    let (m, count) = read_example("input_example08.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}

#[test]
fn example09() -> Result<()> {
    let (m, count) = read_example("input_example09.txt")?;
    let res = solve(m);
    assert_eq!(res, count);
    Ok(())
}
