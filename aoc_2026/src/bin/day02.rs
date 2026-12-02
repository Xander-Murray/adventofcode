use std::fs;
use std::time::Instant;

fn part1(input: &[i64]) -> i64 {
    let mut total_distance = 0;

    let mut current_position = 1;

    for &target_position in input {
        total_distance += steps(current_position, target_position);
        current_position = target_position;
    }

    total_distance
}

fn part2(input: &[i64]) -> i64 {
    let mut counts = [0i64; 7];
    for &pos in input {
        counts[pos as usize] += 1;
    }

    let mut total_distance = 0;
    let mut current_position = 1;

    // sweep backwards
    for pos in [1, 6, 5, 4, 3, 2] {
        let count = counts[pos as usize];
        if count > 0 {
            total_distance += steps(current_position, pos) + (count - 1) * 6;
            current_position = pos;
        }
    }

    total_distance
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn position(c: char) -> Option<i64> {
    match c {
        'r' => Some(1),
        'o' => Some(2),
        'y' => Some(3),
        'g' => Some(4),
        'b' => Some(5),
        'v' => Some(6),
        _ => None,
    }
}

fn steps(from: i64, to: i64) -> i64 {
    (to - from - 1).rem_euclid(6) + 1
}

fn parse(input: &str) -> Vec<i64> {
    input.chars().filter_map(position).collect()
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").unwrap();

    let pattern = parse(&input);

    timed("Part 1", || part1(&pattern));
    timed("Part 2", || part2(&pattern));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "obbvb";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 25);
    }
}
