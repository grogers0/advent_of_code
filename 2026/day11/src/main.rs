use std::collections::BTreeMap;
use std::io::{self, Read};

enum Pred {
    Always, // No if
    LessThan(i64), // if acc < N
    GreaterThan(i64), // if acc > N
}

enum Inst {
    Add(i64), // acc = acc + N
    Sub(i64), // acc = N - acc
}

fn parse(puzzle_input: &str) -> Vec<(Inst, Pred)> {
    puzzle_input.lines().map(|line| {
        assert!(line.starts_with("acc = "));
        let mut line = &line[6..];
        let pred = if let Some(pos) = line.find(" if acc ") {
            let mut sp = line[(pos + 8)..].split(" ");
            let cmp_token = sp.next().unwrap();
            let val = sp.next().unwrap().parse::<i64>().unwrap();
            assert!(sp.next().is_none());
            let pred = match cmp_token {
                "<" => Pred::LessThan(val),
                ">" => Pred::GreaterThan(val),
                _ => panic!(),
            };
            line = &line[..pos];
            pred
        } else {
            Pred::Always
        };
        let tokens = line.split(" ").collect::<Vec<_>>();
        let inst = match tokens.as_slice() {
            ["acc", "+", n] => Inst::Add(n.parse().unwrap()),
            [n, "-", "acc"] => Inst::Sub(n.parse().unwrap()),
            _ => panic!(),
        };
        (inst, pred)
    }).collect()
}

fn part1(instructions: &[(Inst, Pred)]) -> i64 {
    let mut acc = 2026;
    for (inst, pred) in instructions {
        let pred_matches = match pred {
            Pred::Always => true,
            Pred::LessThan(n) => acc < *n,
            Pred::GreaterThan(n) => acc > *n,
        };
        if pred_matches {
            match inst {
                Inst::Add(n) => acc += *n,
                Inst::Sub(n) => acc = *n - acc,
            }
        }
    }
    acc
}

// Closed intervals of [k, v]
struct IntervalSet {
    ranges: BTreeMap<i64, i64>,
}

impl IntervalSet {
    fn new() -> IntervalSet {
        IntervalSet { ranges: BTreeMap::new() }
    }

    fn len(&self) -> u64 {
        let mut sum = 0;
        for (start, end) in &self.ranges {
            sum += (end - start + 1) as u64;
        }
        sum
    }

    fn insert(&mut self, mut start: i64, mut end: i64) {
        if start > end { panic!("{start} must be <= {end}"); }

        // May need to merge into the largest key < start
        let mut to_remove = Vec::new();
        if let Some((&prev_start, &prev_end)) = self.ranges.range(..start).next_back() {
            if prev_end + 1 >= start {
                start = prev_start;
                end = end.max(prev_end);
                to_remove.push(prev_start);
            }
        }

        // Merge any existing intervals which would overlap
        for (&prev_start, &prev_end) in self.ranges.range(start..=(end + 1)) {
            end = end.max(prev_end);
            to_remove.push(prev_start);
        }

        for prev_start in to_remove {
            self.ranges.remove(&prev_start);
        }

        self.ranges.insert(start, end);
    }
}

impl std::fmt::Debug for IntervalSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, (start, end)) in self.ranges.iter().enumerate() {
            if i != 0 { write!(f, ", ")?; }
            write!(f, "[{start},{end}]")?;
        }
        Ok(())
    }
}

impl IntoIterator for IntervalSet {
    type Item = (i64, i64);
    type IntoIter = std::collections::btree_map::IntoIter<i64, i64>;

    fn into_iter(self) -> Self::IntoIter {
        self.ranges.into_iter()
    }
}

fn part2(instructions: &[(Inst, Pred)]) -> usize {
    let mut allowed = IntervalSet::new();
    allowed.insert(2026, 2026);
    for (inst, pred) in instructions.iter().rev() {
        let old_allowed = allowed;
        allowed = IntervalSet::new();
        match (inst, pred) {
            (Inst::Add(n), Pred::Always) => {
                // acc_1 = acc_0 + n
                // acc_0 = acc_1 - n
                for (start, end) in old_allowed {
                    allowed.insert(start - n, end - n);
                }
            },
            (Inst::Sub(n), Pred::Always) => {
                // acc_1 = n - acc_0
                // acc_0 = n - acc_1
                for (start, end) in old_allowed {
                    allowed.insert(n - end, n - start);
                }
            },
            (Inst::Add(n), Pred::LessThan(c)) => {
                // acc_1 = if acc_0 < c { acc_0 + n } else { acc_0 }
                // acc_0 = if acc_1 >= c { acc_1 } AND if acc_1 - n < c { acc_0 = acc_1 - n }
                for (start, end) in old_allowed {
                    if end >= *c {
                        allowed.insert(start.max(*c), end);
                    }

                    // new range is [start - n, end - n]
                    if start - n < *c {
                        allowed.insert(start - n, (end - n).min(*c - 1));
                    }
                }
            },
            (Inst::Sub(n), Pred::LessThan(c)) => {
                // acc_1 = if acc_0 < c { n - acc_0 } else { acc_0 }
                // acc_0 = if acc_1 >= c { acc_1 } AND if n - acc_1 < c { acc_0 = n - acc_1 }
                for (start, end) in old_allowed {
                    if end >= *c {
                        allowed.insert(start.max(*c), end);
                    }

                    // new range is [n - end, n - start]
                    if n - end < *c {
                        allowed.insert(n - end, (n - start).min(*c - 1));
                    }
                }
            },
            (Inst::Add(n), Pred::GreaterThan(c)) => {
                for (start, end) in old_allowed {
                    if start <= *c {
                        allowed.insert(start, end.min(*c));
                    }

                    // new range is [start - n, end - n]
                    if end - n > *c {
                        allowed.insert((start - n).max(*c + 1), end - n);
                    }
                }
            },
            (Inst::Sub(n), Pred::GreaterThan(c)) => {
                for (start, end) in old_allowed {
                    if start <= *c {
                        allowed.insert(start, end.min(*c));
                    }

                    // new range is [n - end, n - start]
                    if n - start > *c {
                        allowed.insert((n - end).max(*c + 1), n - start);
                    }
                }
            },
        }
    }
    allowed.len().try_into().unwrap()
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let instructions = parse(&puzzle_input);
    println!("{}", part1(&instructions));
    println!("{}", part2(&instructions));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";


    #[test]
    fn test_part1() {
        assert_eq!(3545, part1(&parse(EX)));
    }

    #[test]
    fn test_part2() {
        assert_eq!(40, part2(&parse(EX)));
    }
}
