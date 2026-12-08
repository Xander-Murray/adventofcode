use std::fs;
use std::time::Instant;
use std::collections::HashMap;

#[derive(Debug)]
enum Rule {
    At(i64, i64),                 // X is at 123,456
    Offset(i64, i64, String),     // Y is -2,+8 from X
    Between(String, String),      // Z is between X and Y
}

fn part1(rules: &[(String, Rule)]) -> String {
    match solve_linear(rules, "SHOVEL") {
        Some((x, y)) => format!("{x},{y}"),
        None => "SHOVEL not found".to_string(),
    }
}

fn part2(rules: &[(String, Rule)]) -> String {
    match solve_linear(rules, "X") {
        Some((x, y)) => format!("{x},{y}"),
        None => "X can't be determined".to_string(),
    }
}

const EPS: f64 = 1e-9;

// turn every rule into a linear equation and solve the whole system at once
fn solve_linear(rules: &[(String, Rule)], target: &str) -> Option<(i64, i64)> {
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (name, rule) in rules {
        let mut names = vec![name.as_str()];
        match rule {
            Rule::At(..) => {}
            Rule::Offset(_, _, from) => names.push(from.as_str()),
            Rule::Between(a, b) => {
                names.push(a.as_str());
                names.push(b.as_str());
            }
        }
        for n in names {
            let next = index.len();
            index.entry(n).or_insert(next);
        }
    }

    let n = index.len();
    let t = *index.get(target)?;

    let mut m: Vec<Vec<f64>> = Vec::new();
    for (name, rule) in rules {
        let mut row = vec![0.0; n + 2];
        let z = index[name.as_str()];
        match rule {
            // Z = (x, y)
            Rule::At(x, y) => {
                row[z] += 1.0;
                row[n] = *x as f64;
                row[n + 1] = *y as f64;
            }
            // Y - F = (dx, dy)
            Rule::Offset(dx, dy, from) => {
                row[z] += 1.0;
                row[index[from.as_str()]] -= 1.0;
                row[n] = *dx as f64;
                row[n + 1] = *dy as f64;
            }
            // 2Z - A - B = (0, 0)
            Rule::Between(a, b) => {
                row[z] += 2.0;
                row[index[a.as_str()]] -= 1.0;
                row[index[b.as_str()]] -= 1.0;
            }
        }
        m.push(row);
    }

    let pivot_of_col = rref(&mut m, n);

    let r = pivot_of_col[t]?;
    for k in 0..n {
        if k != t && pivot_of_col[k].is_none() && m[r][k].abs() > EPS {
            return None; // depends on something that isn't pinned downa
        }
    }

    Some((m[r][n].round() as i64, m[r][n + 1].round() as i64))
}

fn rref(m: &mut [Vec<f64>], n: usize) -> Vec<Option<usize>> {
    let rows = m.len();
    let width = n + 2;
    let mut pivot_of_col = vec![None; n];
    let mut pr = 0; // next pivot row

    for col in 0..n {
        if pr >= rows {
            break;
        }

        let best = (pr..rows)
            .max_by(|&a, &b| m[a][col].abs().partial_cmp(&m[b][col].abs()).unwrap())
            .unwrap();
        if m[best][col].abs() < EPS {
            continue; // no pivot here: this location is a free variable
        }
        m.swap(pr, best);

        let p = m[pr][col];
        for v in m[pr].iter_mut() {
            *v /= p;
        }

        let pivot_row = m[pr].clone();
        for r in 0..rows {
            if r == pr {
                continue;
            }
            let f = m[r][col];
            if f.abs() > EPS {
                for k in 0..width {
                    m[r][k] -= f * pivot_row[k];
                }
            }
        }

        pivot_of_col[col] = Some(pr);
        pr += 1;
    }

    pivot_of_col
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> Vec<(String, Rule)> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (name, rest) = line
                .split_once(" is ")
                .unwrap_or_else(|| panic!("bad line: {line:?}"));
            (name.to_string(), parse_rule(rest))
        })
        .collect()
}

fn parse_rule(rest: &str) -> Rule {
    if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = parse_pair(coords);
        Rule::At(x, y)
    } else if let Some(names) = rest.strip_prefix("between ") {
        let (a, b) = names.split_once(" and ").unwrap();
        Rule::Between(a.to_string(), b.to_string())
    } else {
        let (coords, from) = rest.split_once(" from ").unwrap();
        let (dx, dy) = parse_pair(coords);
        Rule::Offset(dx, dy, from.to_string())
    }
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn main() {
    let input = fs::read_to_string("inputs/day07.txt").unwrap();

    let instructions = parse(&input);

    timed("Part 1", || part1(&instructions));
    timed("Part 2", || part2(&instructions));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() {
        let rules = parse(EXAMPLE);
        assert_eq!(part1(&rules), "10185,13797");
    }
}
