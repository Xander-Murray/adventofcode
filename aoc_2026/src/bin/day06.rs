use std::fs;
use std::time::Instant;
use std::collections::{HashMap, HashSet};

type Graph = HashMap<u64, HashSet<u64>>;

fn part1(input: &HashMap<u64, HashSet<u64>>) -> i64 {
    let mut seen: HashSet<u64> = HashSet::new();
    let mut frontier = Vec::new();

    for (&id, neighbors) in input {
        if neighbors.len() < 4 {
            seen.insert(id);
            frontier.push(id);
        }
    }

    let mut center = frontier[0];

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &node in &frontier {
            for &neighbor in &input[&node] {
                if seen.insert(neighbor) {
                    center = neighbor; 
                    next.push(neighbor);
                }
            }
        }
        frontier = next;
    }

    center as i64
}


fn part2(input: &Graph) -> String {
    let pins = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    place(input, &pins, 2026).unwrap_or_else(|| "no orientation fits".to_string())
}

fn place(graph: &Graph, pins: &[(u64, (i64, i64))], query: u64) -> Option<String> {
    let pos = layout(graph);

    let (first_id, (tx, ty)) = pins[0];
    for k in 0..8 {
        let (r, c) = transform(k, pos[&first_id]);
        let shift = (tx - r, ty - c);

        let fits = pins.iter().all(|&(id, target)| {
            let (r, c) = transform(k, pos[&id]);
            (r + shift.0, c + shift.1) == target
        });

        if fits {
            let (r, c) = transform(k, pos[&query]);
            return Some(format!("{},{}", r + shift.0, c + shift.1));
        }
    }

    None
}

fn layout(graph: &Graph) -> HashMap<u64, (i64, i64)> {
    let n = (graph.len() as f64).sqrt().round() as i64;

    let corners: Vec<u64> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect();

    let a = corners[0];
    let dist_a = bfs(graph, a);

    let b = *corners.iter().find(|&&c| dist_a[&c] == n - 1).unwrap();
    let dist_b = bfs(graph, b);

    graph
        .keys()
        .map(|&id| {
            let da = dist_a[&id];
            let db = dist_b[&id];
            let col = (da - db + n - 1) / 2;
            let row = da - col;
            (id, (row, col))
        })
        .collect()
}

fn bfs(graph: &Graph, start: u64) -> HashMap<u64, i64> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut frontier = vec![start];
    let mut d = 0;

    while !frontier.is_empty() {
        d += 1;
        let mut next = Vec::new();
        for &node in &frontier {
            for &neighbor in &graph[&node] {
                if !dist.contains_key(&neighbor) {
                    dist.insert(neighbor, d);
                    next.push(neighbor);
                }
            }
        }
        frontier = next;
    }

    dist
}

fn transform(k: usize, (r, c): (i64, i64)) -> (i64, i64) {
    match k {
        0 => (r, c),
        1 => (c, -r),
        2 => (-r, -c),
        3 => (-c, r),
        4 => (r, -c),
        5 => (-c, -r),
        6 => (-r, c),
        _ => (c, r),
    }
}

fn timed<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result} ({:.3} ms)", start.elapsed().as_secs_f64() * 1000.0);
}

fn parse(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut graph: HashMap<u64, HashSet<u64>> = HashMap::new();

    for line in input.lines() {
        let (id, rest) = line.split_once('-').unwrap();
        let id: u64 = id.parse().unwrap();
        for other in rest.split(',') {
            let other: u64 = other.parse().unwrap();
            graph.entry(id).or_default().insert(other);
            graph.entry(other).or_default().insert(id);
        }
    }

    graph
}

fn main() {
    let input = fs::read_to_string("inputs/day06.txt").unwrap();

    let graph= parse(&input);

    timed("Part 1", || part1(&graph));
    timed("Part 2", || part2(&graph));

}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        let input= parse(EXAMPLE);
        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn part2_example() {
        let input = parse(EXAMPLE);
        let pins = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(place(&input, &pins, 7), Some("12,22".to_string()));
    }
}

