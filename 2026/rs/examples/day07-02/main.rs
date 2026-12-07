use anyhow::{Context, Result, bail};
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::ops::{Add, Div, Mul, Sub};
use std::path::PathBuf;

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Exact rational number n/d (always normalized, d > 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Q {
    n: i128,
    d: i128,
}

impl Q {
    fn new(n: i128, d: i128) -> Q {
        let g = gcd(n, d);
        let s = if d < 0 { -1 } else { 1 };
        Q { n: s * n / g, d: s * d / g }
    }
    fn int(n: i64) -> Q {
        Q { n: n as i128, d: 1 }
    }
    fn is_zero(self) -> bool {
        self.n == 0
    }
}

impl Add for Q {
    type Output = Q;
    fn add(self, o: Q) -> Q {
        Q::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
}

impl Sub for Q {
    type Output = Q;
    fn sub(self, o: Q) -> Q {
        Q::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }
}

impl Mul for Q {
    type Output = Q;
    fn mul(self, o: Q) -> Q {
        Q::new(self.n * o.n, self.d * o.d)
    }
}

impl Div for Q {
    type Output = Q;
    fn div(self, o: Q) -> Q {
        Q::new(self.n * o.d, self.d * o.n)
    }
}

/// One linear equation: sum(coef[var] * var) = rhs, solved for x and y at once
/// (both axes share the same coefficients).
#[derive(Clone, Debug)]
struct Row {
    coef: HashMap<usize, Q>,
    rhs: [Q; 2],
}

impl Row {
    fn new(terms: &[(usize, i64)], rhs: [i64; 2]) -> Row {
        let mut row = Row { coef: HashMap::new(), rhs: rhs.map(Q::int) };
        for &(var, c) in terms {
            let nv = row.coef.get(&var).copied().unwrap_or(Q::int(0)) + Q::int(c);
            row.set(var, nv);
        }
        row
    }

    fn set(&mut self, var: usize, v: Q) {
        if v.is_zero() {
            self.coef.remove(&var);
        } else {
            self.coef.insert(var, v);
        }
    }

    /// self -= c * other
    fn sub_scaled(&mut self, other: &Row, c: Q) {
        for (&var, &v) in &other.coef {
            let nv = self.coef.get(&var).copied().unwrap_or(Q::int(0)) - c * v;
            self.set(var, nv);
        }
        for i in 0..2 {
            self.rhs[i] = self.rhs[i] - c * other.rhs[i];
        }
    }
}

/// Incremental Gauss-Jordan elimination. Every stored row has coefficient 1 on its
/// pivot variable and no other pivot variable in it (reduced row echelon form).
#[derive(Default)]
struct Solver {
    pivots: HashMap<usize, Row>,
}

impl Solver {
    fn add(&mut self, mut row: Row) -> Result<()> {
        // Eliminate every existing pivot variable from the new row.
        let hits: Vec<(usize, Q)> = row
            .coef
            .iter()
            .filter(|(var, _)| self.pivots.contains_key(var))
            .map(|(&var, &c)| (var, c))
            .collect();
        for (var, c) in hits {
            row.sub_scaled(&self.pivots[&var], c);
        }

        // Nothing left: the equation was redundant (or contradicts the others).
        let Some((&pivot, &c)) = row.coef.iter().next() else {
            if row.rhs.iter().any(|q| !q.is_zero()) {
                bail!("inconsistent equations");
            }
            return Ok(());
        };

        for q in row.coef.values_mut() {
            *q = *q / c;
        }
        for q in row.rhs.iter_mut() {
            *q = *q / c;
        }

        // Eliminate the new pivot variable from every existing row.
        for prow in self.pivots.values_mut() {
            if let Some(&c) = prow.coef.get(&pivot) {
                prow.sub_scaled(&row, c);
            }
        }
        self.pivots.insert(pivot, row);
        Ok(())
    }

    /// The value of `var` if the equations pin it down.
    fn value(&self, var: usize) -> Option<[Q; 2]> {
        let row = self.pivots.get(&var)?;
        (row.coef.len() == 1).then_some(row.rhs)
    }
}

fn solve(filename: &str, target: &str) -> Result<(i64, i64)> {
    let fp: PathBuf = ["examples/day07-02", filename].iter().collect();
    let content = fs::read_to_string(fp)?;

    let re_coord = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let re_rel = Regex::new(r"^(\w+) is ([\+\-]\d+),([\+\-]\d+) from (\w+)$").unwrap();
    let re_bet = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut id = |name: &str| {
        let n = ids.len();
        *ids.entry(name.to_string()).or_insert(n)
    };
    let num = |s: &str| s.parse::<i64>().unwrap();

    let mut solver = Solver::default();
    for line in content.lines().filter(|l| !l.trim().is_empty()) {
        let row = if let Some(c) = re_coord.captures(line) {
            // u = (x, y)
            Row::new(&[(id(&c[1]), 1)], [num(&c[2]), num(&c[3])])
        } else if let Some(c) = re_rel.captures(line) {
            // u - v = (dx, dy)
            Row::new(&[(id(&c[1]), 1), (id(&c[4]), -1)], [num(&c[2]), num(&c[3])])
        } else if let Some(c) = re_bet.captures(line) {
            // 2u - v - w = 0
            Row::new(&[(id(&c[1]), 2), (id(&c[2]), -1), (id(&c[3]), -1)], [0, 0])
        } else {
            bail!("unparsed line: {line}");
        };
        solver.add(row)?;
    }

    let t = *ids.get(target).with_context(|| format!("unknown node {target}"))?;
    let [x, y] = solver
        .value(t)
        .with_context(|| format!("{target} is not determined by the input"))?;
    if x.d != 1 || y.d != 1 {
        bail!("{target} is not at integer coordinates: {x:?}, {y:?}");
    }
    Ok((x.n as i64, y.n as i64))
}

#[test]
fn example00() -> Result<()> {
    let res = solve("input_example00.txt", "SHOVEL")?;
    assert_eq!(res, (10185, 13797));
    Ok(())
}

fn main() -> Result<()> {
    let res = solve("input.txt", "X")?;
    println!("{res:?}");
    Ok(())
}
