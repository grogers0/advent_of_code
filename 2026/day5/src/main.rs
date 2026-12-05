use std::collections::HashSet;
use std::io::{self, Read};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Op {
    Concat(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn parse(puzzle_input: &str) -> Vec<Op> {
    puzzle_input.trim().split(" ").map(|token| {
        match token {
            "[bksp]" => Op::Backspace,
            "[oct]" => Op::Octal,
            _ if token.starts_with("[*") => {
                Op::Multiply(token[2..(token.len() - 1)].parse().unwrap())
            },
            _ if token.starts_with("[/") => {
                Op::Divide(token[2..(token.len() - 1)].parse().unwrap())
            },
            _ if token.contains("->") => {
                let mut sp = token[1..(token.len() - 1)].split("->");
                let a = sp.next().unwrap().parse().unwrap();
                let b = sp.next().unwrap().parse().unwrap();
                debug_assert!(sp.next().is_none());
                Op::Replace(a, b)
            },
            _ => {
                let v = token[1..(token.len() - 1)].parse().unwrap();
                assert!(v < 10);
                Op::Concat(v)
            }
        }
    }).collect()
}

fn step(val: u64, op: Op) -> u64 {
    match op {
        Op::Concat(x) => val * 10 + x,
        Op::Multiply(x) => val * x,
        Op::Divide(x) => val / x,
        Op::Replace(a, b) => {
            let s = format!("{val}");
            s.replace(&format!("{a}"), &format!("{b}")).parse().unwrap()
        },
        Op::Octal => format!("{val:o}").parse().unwrap(),
        Op::Backspace => val / 10,
    }
}

fn part1(buttons: &[Op]) -> u64 {
    let mut seen = HashSet::new();
    seen.insert(0);
    for _ in 0..3 {
        for val in seen.iter().copied().collect::<Vec<_>>() {
            for op in buttons {
                seen.insert(step(val, *op));
            }
        }
    }
    seen.into_iter().sum()
}

fn part2(buttons: &[Op]) -> u64 {
    let mut seen = HashSet::new();
    let mut queue = Vec::new();
    seen.insert(0);
    queue.push(0);
    while let Some(val) = queue.pop() {
        for op in buttons {
            let val2 = step(val, *op);
            if val2 > 9999 { continue; }
            if seen.insert(val2) {
                queue.push(val2);
            }
        }
    }
    seen.into_iter().sum()
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let buttons = parse(&puzzle_input);
    println!("{}", part1(&buttons));
    println!("{}", part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(4268, part1(&parse(EX)));
    }

    #[test]
    fn test_part2() {
        assert_eq!(35332647, part2(&parse(EX)));
    }
}
