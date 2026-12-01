use std::fs;
use std::time::Instant;
use std::collections::HashMap;

fn part1(left: &[i64], right: &[i64]) -> i64 {
    //shadow
    let mut left = left.to_vec();
    let mut right= right.to_vec();
    //sort both left and right
    left.sort_unstable();
    right.sort_unstable();

    let mut total = 0;

    for (l, r) in left.iter().zip(&right) {
        total += (l - r).abs();
    }

    total


}

fn part2(left: &[i64], right: &[i64]) -> i64 {
    //shadow

    let mut right_counter: HashMap<i64, i64> = HashMap::new();
    let mut total = 0;

    for r in right.iter() {
        *right_counter.entry(*r).or_insert(0) += 1;
    }

    for l in left.iter() {
        if let Some(count) = right_counter.get(l) {
            total += l * count;
        }
    }

    total
    //count how much left is in right multiply by cnt * num and add to total
    //counter for right, iterate over left number if its in add total

}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> (Vec<i64>, Vec<i64>) {
    let mut left = Vec::new();
    let mut right= Vec::new();

    for line in input.lines() {
        let mut parts = line.split_whitespace();
        let l: i64 = parts.next().unwrap().parse().unwrap();
        let r: i64 = parts.next().unwrap().parse().unwrap();
        left.push(l);
        right.push(r);
    }

    (left, right)

}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();

    let (left, right)= parse(&input);

    timed("part 1", || part1(&left, &right));
    timed("part 2", || part2(&left, &right));


}

