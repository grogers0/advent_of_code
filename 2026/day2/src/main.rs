use std::collections::HashMap;
use std::iter::repeat_n;
use std::io::{self, Read};

fn part1(puzzle_input: &str) -> usize {
    const REP: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];
    let mut tot = 0;
    let mut idx = 0;
    for ch in puzzle_input.trim().chars() {
        let mut incr = 1;
        idx = (idx + 1) % REP.len();
        tot += 1;
        while ch != REP[idx] {
            idx = (idx + 1) % REP.len();
            tot += 1;
            incr += 1;
            assert!(incr <= REP.len());
        }
    }
    tot
}

fn part2(puzzle_input: &str) -> usize {
    let mut map = HashMap::new();
    for ch in puzzle_input.trim().chars() {
        map.entry(ch).and_modify(|cnt| *cnt += 1).or_insert(1);
    }

    let mut rewritten = String::with_capacity(puzzle_input.len());
    for ch in ['r', 'v', 'b', 'g', 'y', 'o'] {
        rewritten.extend(repeat_n(ch, map.get(&ch).cloned().unwrap_or(0)));
    }

    // We could calculate it as we build it but this is fine
    part1(&rewritten)
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    println!("{}", part1(&puzzle_input));
    println!("{}", part2(&puzzle_input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
