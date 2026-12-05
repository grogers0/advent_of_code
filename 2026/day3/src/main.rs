use std::io::{self, Read};

struct Map {
    width: usize,
    height: usize,
    grid: Vec<bool>,
}

impl Map {
    fn get(&self, x: usize, y: usize) -> bool {
        self.grid[y * self.width + x]
    }
}

fn parse(puzzle_input: &str) -> Map {
    let height = puzzle_input.lines().count();
    let width = puzzle_input.lines().next().unwrap().chars().count();
    let mut grid = Vec::with_capacity(width * height);
    for line in puzzle_input.lines() {
        assert_eq!(width, line.chars().count());
        for ch in line.chars() {
            let is_tree = match ch {
                '.' => false,
                '#' => true,
                _ => panic!(),
            };
            grid.push(is_tree);
        }
    }
    Map { width, height, grid }
}

fn part1(puzzle_input: &str) -> usize {
    let map = parse(puzzle_input);
    let mut cnt = 0;
    for y in 0..(map.height - 1) {
        for x in 0..(map.width - 1) {
            if !map.get(x, y) { continue; }
            let max_i = std::cmp::min(map.height - y, map.width - x);
            for i in 1..max_i {
                if !map.get(x + i, y + i) { continue; }
                if !map.get(x, y + i) { continue; }
                if !map.get(x + i, y) { continue; }
                cnt += 1;
            }
        }
    }
    cnt
}

fn part2(puzzle_input: &str) -> usize {
    let map = parse(puzzle_input);
    let mut cnt = 0;
    for y in 0..(map.height - 1) {
        for x in 0..(map.width - 1) {
            if !map.get(x, y) { continue; }
            for dy in 0..(map.height - y) {
                for dx in 1..(map.width - x) {
                    let (x, y) = (x + dx, y + dy);
                    if !map.get(x, y) { continue; }

                    if x < dy { continue; }
                    if y + dx >= map.height { continue; }
                    let (x, y) = (x - dy, y + dx);
                    if !map.get(x, y) { continue; }

                    if x < dx { continue; }
                    if y < dy { continue; }
                    let (x, y) = (x - dx, y - dy);
                    if !map.get(x, y) { continue; }

                    cnt += 1;
                }
            }
        }
    }
    cnt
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

        assert_eq!(1, part1("#...#
.....
.....
.....
#...#"));
        assert_eq!(1, part1(".#..#
.....
.....
.#..#
....."));
        assert_eq!(1, part1(".....
.....
.##..
.##..
....."));
        assert_eq!(1, part1("#.###
.##.#
##.##
.#.#.
.##.#"));


        assert_eq!(2, part1("#..#
.##.
.##.
#..#"));
        assert_eq!(2, part1("#...#
.....
..#.#
.....
#.#.#"));
        assert_eq!(2, part1("#...#..
.......
..#...#
.......
#...#..
.......
..#...#"));
        assert_eq!(2, part1(".##..
.##.#
.....
#.##.
..##."));

        assert_eq!(5, part1("#.#.#
.....
#.#.#
.....
#.#.#"));

       assert_eq!(30, part1("#####
#####
#####
#####
#####"));

    }

    #[test]
    fn test_part2() {

    assert_eq!(1, part2("#...#
.....
.....
.....
#...#"));
        assert_eq!(1, part2(".#...
....#
.....
#....
...#."));
        assert_eq!(1, part2("..#..
.....
#...#
.....
..#.."));
        assert_eq!(1, part2("....#..
.......
#......
.......
......#
.......
..#...."));

        assert_eq!(6, part2("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"));
        assert_eq!(6, part2("..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."));

        assert_eq!(5, part2("#.###
.##.#
##.##
.#.#.
.##.#"));

        assert_eq!(196, part2("#######
#######
#######
#######
#######
#######
#######"));


    }
}
