use std::fs;
use std::time::Instant;
use std::collections::HashSet;

#[derive(Debug)]
enum Button<'a> {
    Append(u128, u128),
    Mul(u128),
    Div(u128),
    Replace(&'a str, &'a str),
    Oct,
    Bksp,
}

fn part1(input: &[Button]) -> u128 {
    let mut reachable: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128]; // values reached in the last round
    let mut total: u128 = 0;

    for _ in 0..3 {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in input {
                if let Some(new_value) = press(value, button) {
                    if reachable.insert(new_value) {
                        next.push(new_value);
                        total += new_value;
                    }
                }
            }
        }
        frontier = next;
    }
    total
}

fn part2(input: &[Button]) -> u128 {
    let mut reachable: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    let mut total:u128 = 0;

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in input {
                if let Some(new_value) = press(value, button) {
                    // screen only shows 4 digits
                    if new_value >= 10_000 {
                        continue;
                    }
                    if reachable.insert(new_value) {
                        next.push(new_value);
                        total += new_value;
                    }
                }
            }
        }
        frontier = next;
    }
    total
}

fn press(value: u128, button: &Button) -> Option<u128> {
    match button {
        Button::Append(a,mult) => {
            if value == 0 {
                Some(*a)
            } else {
                value.checked_mul(*mult)?.checked_add(*a)
            }
        }
        Button::Mul(n) => value.checked_mul(*n),
        Button::Div(n) => value.checked_div(*n),
        Button::Replace(a, b) => value.to_string().replace(a, b).parse().ok(),
        Button::Oct => format!("{value:o}").parse().ok(),
        Button::Bksp => Some(value / 10),
    }
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse_button(s: &str) -> Button<'_> {
    if s == "oct" {
        Button::Oct
    } else if s == "bksp" {
        Button::Bksp
    } else if let Some(n) = s.strip_prefix('*') {
        Button::Mul(n.parse().unwrap())
    } else if let Some(n) = s.strip_prefix('/') {
        Button::Div(n.parse().unwrap())
    } else if let Some((a, b)) = s.split_once("->") {
        Button::Replace(a, b)
    } else {
        let n = s.parse().unwrap();
        let mult = 10u128.pow(s.len() as u32);
        Button::Append(n, mult)
    }
}

fn parse(input: &str) -> Vec<Button<'_>> {
    input
        .split_whitespace()
        .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
        .map(parse_button)
        .collect()
}

fn main() {
    let input = fs::read_to_string("inputs/day05.txt").unwrap();

    let buttons = parse(&input);

    timed("Part 1", || part1(&buttons));
    timed("Part 2", || part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        let buttons = parse(EXAMPLE);
        assert_eq!(part1(&buttons), 4268); 
    }

    #[test]
    fn part2_example() {
        let buttons = parse(EXAMPLE);
        assert_eq!(part2(&buttons), 35332647); 
    }

}
