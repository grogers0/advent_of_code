use std::io::{self, Read};

fn instructions_len_valid(barcode: &str, len: usize) -> bool {
    for offset in 0..len {
        let mut seen: Option<char> = None;
        let mut i = 0;
        while offset + i * len < barcode.len() {
            let ch = barcode[(offset + i * len)..].chars().next().unwrap();
            if ch != '?' {
                if seen.is_none() {
                    seen = Some(ch);
                } else if seen != Some(ch) {
                    return false;
                }
            }
            i += 1;
        }
    }
    true
}

fn shortest_instructions_len(barcode: &str) -> usize {
    for len in 1..(barcode.len() + 1) {
        if instructions_len_valid(barcode, len) {
            return len;
        }
    }
    unreachable!();
}

fn part1(puzzle_input: &str) -> usize {
    let mut sum = 0;
    for barcode in puzzle_input.lines() {
        sum += shortest_instructions_len(barcode);
    }
    sum
}

fn part2(puzzle_input: &str) -> usize {
    let mut barcode = String::with_capacity(puzzle_input.len());
    for ch in puzzle_input.chars() {
        match ch {
            'r' | 'o' | 'y' | 'g' | 'b' | 'v' | '?' => barcode.push(ch),
            '\n' => (),
            _ => panic!(),
        };
    }
    shortest_instructions_len(&barcode)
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
        assert_eq!(16, part1("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"));
    }

    #[test]
    fn test_part2() {
        assert_eq!(16, part2("rro??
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
?r??v?r"));
    }
}
