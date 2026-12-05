use anyhow::Result;
use std::fs;

#[test]
fn example00() -> Result<()> {
    let content = fs::read_to_string("examples/day04-01/input_example00.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let barcodes = lines
        .iter()
        .take(lines.len() - 1)
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let expected = lines.last().unwrap().parse::<usize>().unwrap();
    let res = solve(&barcodes);
    assert_eq!(res, expected);
    Ok(())
}

fn solve(barcodes: &Vec<Vec<char>>) -> usize {
    let mut res = 0;
    for barcode in barcodes {
        for i in 1..=barcode.len() {
            let mut window = barcode.iter().take(i).collect::<Vec<_>>();
            let m = barcode
                .chunks(i)
                .map(|chunk| chunk.iter().collect::<Vec<_>>())
                .map(|chunk| {
                    chunk
                        .iter()
                        .zip(0..window.len())
                        .map(|(c, wi)| {
                            if c == &window[wi] || c == &&'?' {
                                true
                            } else if window[wi] == &'?' {
                                window[wi] = c;
                                true
                            } else {
                                false
                            }
                        })
                        .all(|b| b)
                })
                .all(|b| b);
            if m {
                // println!("{barcode:?} {window:?} {i}");
                res += i;
                break;
            }
        }
    }
    res
}

fn main() -> Result<()> {
    let content = fs::read_to_string("examples/day04-01/input.txt")?;
    let lines = content.trim().split('\n').collect::<Vec<_>>();
    let barcodes = lines
        .iter()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let res = solve(&barcodes);
    println!("{res}");
    Ok(())
}
