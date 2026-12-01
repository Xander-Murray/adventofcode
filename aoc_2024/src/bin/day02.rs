use std::fs;
use std::time::Instant;
use std::collections::HashMap;

fn part1(reports: &[Vec<i64>]) -> i64 {
    reports.iter().filter(|report| is_safe(report)).count() as i64
}


fn part2(reports: &[Vec<i64>]) -> i64 {
    0
}

fn is_safe(report: &[i64]) -> bool {
    if !(is_ascending(report) || is_descending(report)) {
        return false;
    }
    for i in 1..report.len() {
        let diff = (report[i] - report[i - 1]).abs();
        if !(1..=3).contains(&diff) {
            return false;
        }
    }
    true
}

fn is_ascending(report: &[i64]) -> bool {
    for i in 1..report.len() {
        if report[i] < report[i - 1] {
            return false;
        }
    }
    true
}

fn is_descending(report: &[i64]) -> bool {
    for i in 1..report.len() {
        if report[i] > report[i - 1] {
            return false;
        }
    }
    true
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> Vec<Vec<i64>>{
    let mut reports = Vec::new();

    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let level: Vec<i64> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        reports.push(level);
    }
    reports


}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").unwrap();

    let reports = parse(&input);

    timed("part 1", || part1(&reports));
    timed("part 2", || part2(&reports));


}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\n
        7 6 4 2 1
        1 2 7 8 9
        9 7 6 2 1
        1 3 2 4 5
        8 6 4 4 1
        1 3 6 7 9
        ";
    #[test]
    fn test_part1() {
        let reports = parse(EXAMPLE);
        assert_eq!(part1(&reports), 2);
    }
}
