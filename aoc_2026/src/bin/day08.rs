use std::fs;
use std::time::Instant;

struct Input {
    seed: Vec<u8>,
    start: usize,
    len: usize,
}

fn part1(input: &Input) -> String {
    let needed = input.start + input.len - 1;
    let s = extend(&input.seed, needed);

    let from = input.start - 1;
    String::from_utf8(s[from..from + input.len].to_vec()).unwrap()
}

fn part2(input: &Input) -> String {
    let from = input.start + 100_000_000_000_000 - 1;

    (0..input.len)
        .map(|i| letter_at(&input.seed, from + i) as char)
        .collect()
}

fn letter_at(seed: &[u8], mut p: usize) -> u8 {
    let l0 = seed.len();

    while p >= l0 {
        // how far past the seed we are
        let m = p - l0;

        let mut k = ((((8 * m + 1) as f64).sqrt() - 1.0) / 2.0) as usize;
        while k * (k + 1) / 2 > m {
            k -= 1; // fix float rounding if k came out too big
        }
        while (k + 1) * (k + 2) / 2 <= m {
            k += 1; 
        }

        let j = m - k * (k + 1) / 2;
        p = 2 * k - j;
    }

    seed[p]
}

fn extend(seed: &[u8], needed: usize) -> Vec<u8> {
    let mut s = seed.to_vec();
    let mut n = 1;

    while s.len() < needed {
        for i in (n - 1..2 * n - 1).rev() {
            let c = s[i];
            s.push(c);
        }
        n += 1;
    }

    s
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> Input {
    let mut seed = Vec::new();
    let mut start = 0;
    let mut len = 0;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (key, value) = line
            .split_once(": ")
            .unwrap_or_else(|| panic!("bad line: {line:?}"));
        match key.trim() {
            "Seed" => seed = value.trim().as_bytes().to_vec(),
            "Password start" => start = value.trim().parse().unwrap(),
            "Password length" => len = value.trim().parse().unwrap(),
            _ => panic!("unknown key: {key:?}"),
        }
    }

    Input { seed, start, len }
}

fn main() {
    let input = fs::read_to_string("inputs/day08.txt").unwrap();

    let parsed = parse(&input);

    timed("Part 1", || part1(&parsed));
    timed("Part 2", || part2(&parsed));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), "dceacbed");
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), "edebcaac");
    }

}
