use std::collections::{HashMap, HashSet};
use std::io::{self, Read};

fn parse(puzzle_input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut adjacencies: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in puzzle_input.lines() {
        let mut sp = line.split("-");
        let a = sp.next().unwrap().parse().unwrap();
        let bs = sp.next().unwrap();
        assert!(sp.next().is_none());
        for b in bs.split(",").map(|s| s.parse().unwrap()) {
            adjacencies.entry(a).or_default().insert(b);
            adjacencies.entry(b).or_default().insert(a);
        }
    }
    adjacencies
}

fn create_square(adjacencies: &HashMap<usize, HashSet<usize>>) -> Vec<usize> {
    let len = adjacencies.len().isqrt();
    debug_assert_eq!(len * len, adjacencies.len());
    let mut used = HashSet::new();
    let mut square = vec![0; adjacencies.len()];
    for y in 0..len {
        for x in 0..len {
            let id = if y == 0 && x == 0 {
                adjacencies.iter().filter(|(_, others)| others.len() == 2)
                    .map(|(id, _)| *id).next().unwrap()
            } else if y == 0 && x == len - 1 {
                *adjacencies[&square[y * len + x - 1]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 2)
                    .next().unwrap()
            } else if y == 0 {
                *adjacencies[&square[y * len + x - 1]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 3)
                    .next().unwrap()
            } else if y == len - 1 && x == 0 {
                *adjacencies[&square[(y - 1) * len + x]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 2)
                    .next().unwrap()
            } else if y == len - 1 && x == len - 1 {
                *adjacencies[&square[(y - 1) * len + x]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 2
                        && adjacencies[&square[y * len + x - 1]].contains(id))
                    .next().unwrap()
            } else if y == len - 1 {
                *adjacencies[&square[(y - 1) * len + x]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 3
                        && adjacencies[&square[y * len + x - 1]].contains(id))
                    .next().unwrap()
            } else if x == 0 {
                *adjacencies[&square[(y - 1) * len + x]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 3)
                    .next().unwrap()
            } else if x == len - 1 {
                *adjacencies[&square[(y - 1) * len + x]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 3)
                    .next().unwrap()
            } else {
                *adjacencies[&square[(y - 1) * len + x]].iter()
                    .filter(|&id| !used.contains(id) && adjacencies[id].len() == 4
                        && adjacencies[&square[y * len + x - 1]].contains(id))
                    .next().unwrap()
            };
            square[y * len + x] = id;
            used.insert(id);
        }
    }
    square
}

fn part1(square: &[usize]) -> usize {
    let len = square.len().isqrt();
    debug_assert_eq!(len * len, square.len());
    square[(len / 2) * len + (len / 2)]
}

fn flipped(orig: &[usize]) -> Vec<usize> {
    let len = orig.len().isqrt();
    let mut ret = vec![0; orig.len()];
    for y in 0..len {
        for x in 0..len {
            ret[(len - y - 1) * len + x] = orig[y * len + x];
        }
    }
    ret
}


fn rotated(orig: &[usize]) -> Vec<usize> {
    let len = orig.len().isqrt();
    let mut ret = vec![0; orig.len()];
    for y in 0..len {
        for x in 0..len {
            ret[x * len + len - y - 1] = orig[y * len + x];
        }
    }
    ret
}

fn find_id(square: &[usize], id: usize) -> (usize, usize) {
    let len = square.len().isqrt();
    for y in 0..len {
        for x in 0..len {
            if square[y * len + x] == id {
                return (x, y);
            }
        }
    }
    panic!()
}


fn part2(square: &Vec<usize>) -> String {
    let squares = vec![
        square.clone(),
        rotated(&square),
        rotated(&rotated(&square)),
        rotated(&rotated(&rotated(&square))),
        flipped(&square),
        rotated(&flipped(&square)),
        rotated(&rotated(&flipped(&square))),
        rotated(&rotated(&rotated(&flipped(&square)))),
    ];

    let len = square.len().isqrt();
    for square in squares {
        let (x1, y1) = find_id(&square, 1);
        let dx = 47usize.wrapping_sub(x1);
        let dy = 30usize.wrapping_sub(y1);

        let x2 = 29usize.wrapping_sub(dx);
        let y2 = 59usize.wrapping_sub(dy);
        if x2 >= len || y2 >= len || square[y2 * len + x2] != 2 {
            continue;
        }

        let x3 = 56usize.wrapping_sub(dx);
        let y3 = 35usize.wrapping_sub(dy);
        if x3 >= len || y3 >= len || square[y3 * len + x3] != 3 {
            continue;
        }

        let (x, y) = find_id(&square, 2026);
        let x = x.wrapping_add(dx);
        let y = y.wrapping_add(dy);
        return format!("{x},{y}");
    }

    panic!();
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let adjacencies = parse(&puzzle_input);
    let square = create_square(&adjacencies);
    println!("{}", part1(&square));
    println!("{}", part2(&square));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    
    #[test]
    fn test_part1() {
        assert_eq!(6, part1(&create_square(&parse(EX))));
    }
}
