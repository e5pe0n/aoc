use anyhow::Result;
use regex::Regex;
use std::{collections::HashSet, fs};

#[test]
fn example00() -> Result<()> {
    let content = fs::read_to_string("examples/day05-02/input_example00.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let buttons = lines.first().unwrap().split(' ').collect::<Vec<_>>();
    let buttons = build_buttons(&buttons);
    let expected = lines.last().unwrap().parse::<usize>().unwrap();
    let mut ns: HashSet<usize> = HashSet::new();
    dfs(&buttons, 0, &mut ns);
    let res: usize = ns.iter().sum();
    assert_eq!(res, expected);
    Ok(())
}

fn build_buttons(buttons: &[&str]) -> Vec<Box<dyn Fn(usize) -> usize>> {
    let re_digit = Regex::new(r"\[(\d)\]").unwrap();
    let re_mul = Regex::new(r"\[\*(\d)\]").unwrap();
    let re_div = Regex::new(r"\[/(\d)\]").unwrap();
    let re_replace = Regex::new(r"\[(\d)->(\d)\]").unwrap();
    let re_oct = Regex::new(r"\[oct\]").unwrap();
    let re_bksp = Regex::new(r"\[bksp\]").unwrap();

    buttons
        .iter()
        .map(|button| -> Box<dyn Fn(usize) -> usize> {
            if let Some(caps) = re_digit.captures(button) {
                let m = caps[1].parse::<usize>().unwrap();
                Box::new(move |n: usize| n * 10 + m)
            } else if let Some(caps) = re_mul.captures(button) {
                let m = caps[1].parse::<usize>().unwrap();
                Box::new(move |n: usize| n * m)
            } else if let Some(caps) = re_div.captures(button) {
                let m = caps[1].parse::<usize>().unwrap();
                Box::new(move |n: usize| n / m)
            } else if let Some(caps) = re_replace.captures(button) {
                let from = caps[1].to_string();
                let to = caps[2].to_string();
                Box::new(move |n: usize| {
                    n.to_string().replace(&from, &to).parse::<usize>().unwrap()
                })
            } else if re_oct.is_match(button) {
                Box::new(|n: usize| {
                    let mut stack: Vec<usize> = vec![];
                    let mut n = n;
                    while n != 0 {
                        stack.push(n % 8);
                        n /= 8
                    }
                    let mut value = 0;
                    while !stack.is_empty() {
                        value = value * 10 + stack.pop().unwrap();
                    }
                    value
                })
            } else if re_bksp.is_match(button) {
                Box::new(|n: usize| n / 10)
            } else {
                panic!("unexpected button: {button}");
            }
        })
        .collect()
}

fn dfs(buttons: &[Box<dyn Fn(usize) -> usize>], curr: usize, ns: &mut HashSet<usize>) {
    if ns.contains(&curr) {
        return;
    }

    ns.insert(curr);
    for button in buttons {
        let value = button(curr);
        if value >= 10_000 {
            continue;
        }
        dfs(buttons, value, ns);
    }
}

fn main() -> Result<()> {
    let content = fs::read_to_string("examples/day05-02/input.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let buttons = lines.first().unwrap().split(' ').collect::<Vec<_>>();
    let buttons = build_buttons(&buttons);
    let mut ns: HashSet<usize> = HashSet::new();
    dfs(&buttons, 0, &mut ns);
    let res: usize = ns.iter().sum();
    println!("{res}");
    Ok(())
}
