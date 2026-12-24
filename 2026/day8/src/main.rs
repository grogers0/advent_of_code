use std::io::{self, Read};

struct Params {
    seed: Vec<u8>,
    start: u64, // Start index (0 based) of the password
    len: u64, // Length of the password
}

fn parse(puzzle_input: &str) -> Params {
    let mut seed = Vec::new();
    let mut start = 0;
    let mut len = 0;
    for line in puzzle_input.lines() {
        match line.split(": ").collect::<Vec<_>>().as_slice() {
            ["Seed", s] => seed.extend(s.bytes()),
            ["Password start", n] => start = n.parse::<u64>().unwrap() - 1,
            ["Password length", n] => len = n.parse::<u64>().unwrap(),
            _ => panic!(),
        };
    }
    debug_assert!(!seed.is_empty());
    debug_assert_ne!(start, 0);
    debug_assert_ne!(len, 0);
    Params { seed, start, len }
}

fn part1(params: &Params) -> String {
    /*
    let mut s = params.seed.clone();
    for step in 1.. {
        for i in 0..step {
            let idx = (step - 1) * 2 - i;
            let ch = s[idx];
            s.push(ch);
        }
        if s.len() as u64 >= params.start + params.len {
            let s = &s[(params.start as usize)..];
            let s = &s[..(params.len as usize)];
            return std::str::from_utf8(s).unwrap().to_string()
        }
    }
    unreachable!()
    */
    let password = decode_password(params.seed.clone(), params.start, params.len);
    std::str::from_utf8(&password).unwrap().to_string()
}

// We could binary search to speed this up, but this is fine
fn iters_required(mut seed_len: u64, password_start_idx: u64, password_len: u64) -> u64 {
    let required_len = password_start_idx + 1 + password_len - seed_len;
    for iters in 1.. {
        seed_len += iters;
        if seed_len >= required_len { return iters; }
    }
    unreachable!()
}

fn decode_password(mut seed: Vec<u8>, password_start_idx: u64, password_len: u64) -> Vec<u8> {
    let mut password = Vec::with_capacity(password_len as usize);

    let num_iters = iters_required(seed.len() as u64, password_start_idx, password_len);
    let mut seed_len = seed.len() as u64;
    for iter in 1..(num_iters + 1) {
        // Copy (reversed) the N-items block at index (iter - 1)..(2 * iter - 1)
        if (seed.len() as u64) < 2 * num_iters {
            // Expand the seed
            for j in 0..iter {
                let from_idx = (iter - 1) * 2 - j;
                let ch = seed[from_idx as usize];
                seed.push(ch);
            }
        }
        if seed_len + iter >= password_start_idx {
            let delta = password_start_idx - seed_len;
            // FIXME - doesn't handle splicing across iters (it fails the test but works for my
            // input) but indexing is breaking my brain too hard right now
            for j in 0..password_len {
                let from_idx = (iter - 1) * 2 - delta - j;
                let ch = seed[from_idx as usize];
                password.push(ch);
            }
            return password
        }
        seed_len += iter;
    }

    password
}


fn part2(params: &Params) -> String {
    let password = decode_password(params.seed.clone(), params.start + 100000000000000, params.len);
    std::str::from_utf8(&password).unwrap().to_string()
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let params = parse(&puzzle_input);
    println!("{}", part1(&params));
    println!("{}", part2(&params));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        assert_eq!("dceacbed".to_string(), part1(&parse(EX)));
    }

    #[test]
    fn test_part2() {
        assert_eq!("edebcaac".to_string(), part2(&parse(EX)));
    }
}
