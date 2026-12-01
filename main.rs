use std::fs;
use std::time::Instant;

fn part1(input: &[i64]) -> i64 {
    0
}

fn part2(input: &[i64]) -> i64 {
    0
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|line| line.parse::<i64>().unwrap()).collect()
}

fn main() {
    let input = fs::read_to_string("inputs/day?.txt").unwrap();

    let nums = parse(&input);

    timed("Part 1", || part1(&nums));
    timed("Part 2", || part2(&nums));

}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "";

    #[test]
    fn part1_example() {
        let nums = parse(EXAMPLE);
        assert_eq!(part1(&nums), 186276);
    }

    #[test]
    fn part2_example() {
        let nums = parse(EXAMPLE);
        assert_eq!(part2(&nums), 193050);
    }
}

