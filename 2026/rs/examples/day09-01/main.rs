use anyhow::Result;
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

fn solve(filename: &str) -> Result<usize> {
    let fp: PathBuf = ["examples/day08-01", filename].iter().collect();
    let content = fs::read_to_string(fp)?;
    let lines = content
        .trim()
        .split('\n')
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let height = lines.len() + 2;
    let width = lines[0].len() + 2;
    let mut board = vec![vec!['#'; width]];
    board.extend(
        lines
            .iter()
            .map(|line| vec![vec!['#'], *line, vec!['#']].concat()),
    );
    board.push(vec!['#'; width]);
    // 1 2 4 8
    let didj: Vec<(i64, i64)> = vec![(-1, 0), (0, 1), (1, 0), (0, -1)];
    for i in 1..height - 1 {
        for j in 1..width - 1 {
            if board[i][j] != '.' {
                continue;
            }
            let damaged = 0;
            let traces = 0;
            for (k, (di, dj)) in didj.iter().enumerate() {
                let ii = i as i64 + di;
                let jj = j as i64 + dj;
                if board[ii as usize][jj as usize] == '#' {
                    damaged += 1 << k;
                }
            }
            if let Some(trace) = match damaged {
                3 => Some('7'),
                5 => Some('-'),
                9 => Some('F'),
                6 => Some('J'),
                10 => Some('|'),
                12 => Some('L'),
                _ => None,
            } {
                board[i][j] = trace;
            }
        }
    }

    let traces = vec!['|', '-', 'F', '7', 'L', 'J'];
    for i in 1..height - 1 {
        for j in 1..width - 1 {
            if !traces.contains(&board[i][j]) {
                continue;
            }
            let q = VecDeque::new();
            let damaged = 0;
            let traces = 0;
            for (k, (di, dj)) in didj.iter().enumerate() {
                let ii = i as i64 + di;
                let jj = j as i64 + dj;
                if board[ii as usize][jj as usize] == '#' {
                    damaged += 1 << k;
                }
            }
            if let Some(trace) = match damaged {
                3 => Some('7'),
                5 => Some('-'),
                9 => Some('F'),
                6 => Some('J'),
                10 => Some('|'),
                12 => Some('L'),
                _ => None,
            } {
                board[i][j] = trace;
            }
        }
    }

    Ok(res)
}

#[test]
fn example00() -> Result<()> {
    let res = solve("input_example00.txt").unwrap();
    assert_eq!(res, 290521);
    Ok(())
}

#[test]
fn example01() -> Result<()> {
    let res = solve("input_example01.txt").unwrap();
    assert_eq!(res, 50104);
    Ok(())
}

#[test]
fn example02() -> Result<()> {
    let res = solve("input_example02.txt").unwrap();
    assert_eq!(res, 1853455);
    Ok(())
}

fn main() -> Result<()> {
    let res = solve("input.txt").unwrap();
    println!("{res:?}");
    Ok(())
}
