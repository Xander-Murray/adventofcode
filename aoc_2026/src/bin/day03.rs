use std::fs;
use std::time::Instant;
use std::collections::HashSet;

fn part1(input: &HashSet<(i64, i64)>) -> i64 {
    let mut squares = 0;
    for &(r, c) in input {
        for &(r2, c2) in input {
            if r2 == r && c2 > c {
                let d = c2 - c;
                if input.contains(&(r + d, c)) && input.contains(&(r + d, c2)) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(input: &HashSet<(i64, i64)>) -> i64 {
    let mut squares= 0;

    for &(r1, c1) in input {
        for &(r2, c2) in input {
            if (r1, c1) == (r2, c2) {
                continue;
            }

            // side vector A to B
            let dr = r2 - r1;
            let dc = c2 - c1;

            // rotate 90: (dr, dc) to (-dc, dr)
            let c = (r2 - dc, c2 + dr);
            let d = (r1 - dc, c1 + dr);

            if input.contains(&c) && input.contains(&d) {
                squares += 1;
            }
        }
    }
    squares / 4
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> HashSet<(i64, i64)> {
    let mut points = HashSet::new();

    for (row, line) in input.lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
            points.insert((row as i64, col as i64));
            }
        }
    }
    points
}

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").unwrap();

    let forest = parse(&input);

    timed("Part 1", || part1(&forest));
    timed("Part 2", || part2(&forest));

}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    #[test]
    fn part1_example() {
        let forest= parse(EXAMPLE);
        assert_eq!(part1(&forest), 5);
    }

    #[test]
    fn part2_example() {
        let forest= parse(EXAMPLE);
        assert_eq!(part2(&forest), 6);
    }
}

