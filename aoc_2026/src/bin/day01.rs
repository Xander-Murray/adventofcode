use std::fs;
use std::time::Instant;
use std::collections::HashMap;
use std::cmp::Reverse;

fn part1(input: &[i64]) -> i64 {
    // dictionary, as we see a number if its not in there we add it and increment the value to 1
    // then we will sort and return the product of the top 3
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for &id in input {
        *counts.entry(id).or_insert(0) += 1;
    }

    //sort counts and grab top 3
    let mut pairs: Vec<(i64, i64)> = counts.into_iter().collect();
    pairs.sort_unstable_by_key(|&(id, count)| (Reverse(count), Reverse(id)));
    pairs.iter().take(3).map(|&(id, _) | id).product()
}

fn part2(input: &[i64]) -> i64 {
    // dictionary, as we see a number if its not in there we add it and increment the value to 1 
    // then we will sort and return the product of the bottom 3
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for &id in input {
        *counts.entry(id).or_insert(0) += 1;
    }

    //sort counts and grab bottom 3
    let mut pairs: Vec<(i64, i64)> = counts.into_iter().collect();
    pairs.sort_unstable_by_key(|&(id, count)| (count, Reverse(id)));
    pairs.iter().take(3).map(|&(id, _) | id).product()
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();

    let nums = parse(&input);

    timed("Part 1", || part1(&nums));
    timed("Part 2", || part2(&nums));

}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "\
        57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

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

