use anyhow::Result;
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

fn robot(region: &Vec<Vec<char>>, (i, j): (usize, usize), dists: &mut Vec<Vec<usize>>) {
    let didj: Vec<(i64, i64)> = vec![(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut q = VecDeque::from([(i, j, 0)]);
    while !q.is_empty() {
        let (i, j, d) = q.pop_front().unwrap();
        if d >= dists[i][j] {
            continue;
        }
        dists[i][j] = d;
        if region[i][j] == 'S' {
            break;
        }
        for (di, dj) in &didj {
            let ii = (i as i64 + di) as usize;
            let jj = (j as i64 + dj) as usize;
            if region[ii][jj] != '#' {
                q.push_back((ii, jj, d + 1));
            }
        }
    }
}

fn robots(region: &Vec<Vec<char>>, ijs: Vec<(usize, usize)>, dists: Vec<Vec<usize>>) -> usize {
    let didj: Vec<(i64, i64)> = vec![(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut q = VecDeque::from([(ijs, 0)]);
    let mut res = 0;
    while !q.is_empty() {
        let (ijs, d) = q.pop_front().unwrap();
        if ijs.iter().all(|(i, j)| region[*i][*j] == 'S') {
            res = d;
            break;
        }
        for (di, dj) in &didj {
            let iijjs = ijs
                .iter()
                .map(|(i, j)| ((*i as i64 + di) as usize, (*j as i64 + dj) as usize))
                .collect::<Vec<(usize, usize)>>();
            if ijs.iter().zip(&iijjs).any(|((i, j), (ii, jj))| {
                region[*ii][*jj] != '#' && dists[*ii][*jj] > dists[*i][*j]
            }) {
                q.push_back((
                    ijs.iter()
                        .zip(&iijjs)
                        .map(|((i, j), (ii, jj))| {
                            if region[*ii][*jj] != '#' {
                                (*ii, *jj)
                            } else {
                                (*i, *j)
                            }
                        })
                        .collect::<Vec<_>>(),
                    d + 1,
                ));
            }
        }
    }
    res
}

fn solve(filename: &str) -> Result<usize> {
    let fp: PathBuf = ["examples/day10-02", filename].iter().collect();
    let content = fs::read_to_string(fp)?;
    let regions = content
        .trim()
        .split("\n\n")
        .map(|region| {
            region
                .split('\n')
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut res = 1;
    for region in &regions {
        let mut ijs = vec![];
        let mut dists = vec![vec![usize::MAX; region[0].len()]; region.len()];
        for i in 1..region.len() - 1 {
            for j in 1..region[0].len() - 1 {
                if region[i][j] == '@' {
                    robot(region, (i, j), &mut dists);
                    ijs.push((i, j));
                }
            }
        }
        let t = robots(region, ijs, dists);
        println!("{t}");
        res *= t;
    }

    Ok(res)
}

#[test]
fn example00() -> Result<()> {
    let res = solve("input_example00.txt").unwrap();
    assert_eq!(res, 21 * 16 * 34);
    Ok(())
}

fn main() -> Result<()> {
    let res = solve("input.txt").unwrap();
    println!("{res:?}");
    Ok(())
}
