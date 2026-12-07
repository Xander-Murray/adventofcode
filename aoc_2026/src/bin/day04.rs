use std::fs;
use std::time::Instant;

fn part1(input: &[&[u8]]) -> i64 {
    let mut total = 0;
    for barcode in input {
        total += min_instructions(barcode) as i64;
    }
    total
}

fn part2(input: &[u8]) -> i64 {
    min_instructions(input) as i64
}

fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len()).find(|&p| fits(barcode, p)).unwrap_or(0)
}

fn fits(barcode: &[u8], p: usize) -> bool {
    let mut seen = vec![b'?'; p];
    for (i, &c) in barcode.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        let slot = &mut seen[i % p];
        if *slot == b'?' {
            *slot = c;
        } else if *slot != c {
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

fn parse(input: &str) -> Vec<&[u8]> {
    input.lines().map(|line| line.as_bytes()).collect()
}

fn parse2(input: &str) -> Vec<u8> {
    input.lines().flat_map(|line| line.bytes()).collect()
}

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").unwrap();

    let barcodes = parse(&input);

    timed("Part 1", || part1(&barcodes));
    timed("Part 2", || part2(&parse2(&input)));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    
    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";


    #[test]
    fn part1_example() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn part2_example() {
        let input = parse2(EXAMPLE2);
        assert_eq!(part2(&input), 16)
    }
}
