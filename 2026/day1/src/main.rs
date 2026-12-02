use std::collections::{HashMap, BinaryHeap};
use std::cmp::Reverse;
use std::io::{self, Read};

fn parse(puzzle_input: &str) -> Vec<u64> {
    puzzle_input.lines().map(|line| line.parse::<u64>().unwrap()).collect()
}

fn part1(ids: &[u64]) -> u64 {
    let mut map = HashMap::new();
    for id in ids {
        map.entry(id).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut heap = BinaryHeap::new();
    for (id, cnt) in map {
        heap.push((cnt, id));
    }
    let mut product = 1;
    for _ in 0..3 {
        product *= heap.pop().unwrap().1;
    }
    product
}

fn part2(ids: &[u64]) -> u64 {
    let mut map = HashMap::new();
    for id in ids {
        map.entry(id).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut heap = BinaryHeap::new();
    for (id, cnt) in map {
        heap.push(Reverse((cnt, id)));
    }
    let mut product = 1;
    for _ in 0..3 {
        product *= heap.pop().unwrap().0.1;
    }
    product
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let ids = parse(&puzzle_input);
    println!("{}", part1(&ids));
    println!("{}", part2(&ids));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "57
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
    fn test_part1() {
        assert_eq!(part1(&parse(EX)), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EX)), 193050);
    }
}
