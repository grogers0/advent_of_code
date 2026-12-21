use std::cmp::Reverse;
use std::collections::{HashSet, VecDeque, BinaryHeap};
use std::io::{self, Read};

#[derive(Clone)]
struct Map {
    width: usize,
    height: usize,
    walls: Vec<bool>,
    robot_x: usize,
    robot_y: usize,
    shelter_x: usize,
    shelter_y: usize,
}

impl Map {
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    fn is_wall(&self, x: usize, y: usize) -> bool {
        self.walls[self.idx(x, y)]
    }
}

impl std::fmt::Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for y in 0..self.height {
            if y != 0 { writeln!(f, "")?; }
            for x in 0..self.width {
                let ch = match self.is_wall(x, y) {
                    false => {
                        if self.robot_x == x && self.robot_y == y {
                            '@'
                        } else if self.shelter_x == x && self.shelter_y == y {
                            'S'
                        } else {
                            '.'
                        }
                    },
                    true => '#',
                };
                write!(f, "{ch}")?;
            }
        }
        Ok(())
    }
}

fn parse(puzzle_input: &str) -> Vec<Vec<Map>> {
    puzzle_input.split("\n\n").map(|map_str| {
        let height = map_str.lines().count();
        let width = map_str.lines().next().unwrap().chars().count();
        let mut walls = Vec::with_capacity(width * height);
        let mut robots = HashSet::new();
        let mut shelters = HashSet::new();
        for (y, line) in map_str.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                let is_wall = match ch {
                    '#' => true,
                    '.' => false,
                    'S' => {
                        shelters.insert((x, y));
                        false
                    },
                    '@' => {
                        robots.insert((x, y));
                        false
                    },
                    _ => panic!(),
                };
                walls.push(is_wall);
            }
        }

        let map = Map { width, height, walls, robot_x: 0, robot_y: 0, shelter_x: 0, shelter_y: 0 };

        let mut submaps = Vec::new();
        let mut prev_x = 0;
        for x in 1..map.width {
            if (0..map.height).all(|y| map.is_wall(x, y)) {
                let width = x - prev_x + 1;
                let height = map.height;
                let mut walls = Vec::with_capacity(width * height);
                for y in 0..map.height {
                    for x2 in prev_x..=x {
                        walls.push(map.is_wall(x2, y));
                    }
                }
                assert_eq!(width * height, walls.len());
                let mut robot_x = 0;
                let mut robot_y = 0;
                let mut seen_robot = false;
                let mut shelter_x = 0;
                let mut shelter_y = 0;
                let mut seen_shelter = false;
                for (xr, yr) in robots.iter().copied() {
                    if xr > prev_x && xr < x {
                        assert!(!seen_robot);
                        robot_x = xr - prev_x;
                        robot_y = yr;
                        seen_robot = true;
                    }
                }
                for (xs, ys) in shelters.iter().copied() {
                    if xs > prev_x && xs < x {
                        assert!(!seen_shelter);
                        shelter_x = xs - prev_x;
                        shelter_y = ys;
                        seen_shelter = true;
                    }
                }
                assert!(seen_robot);
                assert!(seen_shelter);
                submaps.push(Map { width, height, walls, robot_x, robot_y, shelter_x, shelter_y });
                prev_x = x;
            }
        }
        assert_eq!(prev_x, map.width - 1);
        submaps
    }).collect::<Vec<_>>()
}

fn part1(maps: &[Vec<Map>]) -> usize {
    maps.iter().map(|submaps| {
        submaps.iter().map(|submap| {
            let mut queue = VecDeque::new();
            queue.push_back((0, submap.robot_x, submap.robot_y));
            let mut seen = HashSet::new();
            while let Some((steps, x, y)) = queue.pop_front() {
                if x == submap.shelter_x && y == submap.shelter_y { return steps; }
                if !seen.insert((x, y)) { continue; }
                for (x2, y2) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if submap.is_wall(x2, y2) { continue; }
                    queue.push_back((steps + 1, x2, y2));
                }
            }
            unreachable!()
        }).sum::<usize>()
    }).product::<usize>()
}

#[derive(Debug)]
enum Dir {
    Up, Down, Left, Right
}

fn calc_heuristic(submaps: &[Map]) -> Vec<Vec<usize>> {
    submaps.iter().map(|submap| {
        let mut heuristic = vec![0; submap.width * submap.height];
        let mut queue = VecDeque::new();
        queue.push_back((0, submap.shelter_x, submap.shelter_y));
        while let Some((steps, x, y)) = queue.pop_front() {
            if heuristic[submap.idx(x, y)] != 0 { continue; }
            if x != submap.shelter_x || y != submap.shelter_y {
                heuristic[submap.idx(x, y)] = steps;
            }
            for (x2, y2) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if submap.is_wall(x2, y2) { continue; }
                queue.push_back((steps + 1, x2, y2));
            }
        }
        heuristic
    }).collect()
}

fn part2(maps: &[Vec<Map>]) -> usize {
    maps.iter().map(|submaps| {
        let heuristic = calc_heuristic(submaps);

        let init_robots = submaps.iter().map(|sm| (sm.robot_x, sm.robot_y)).collect::<Vec<_>>();
        let shelters = submaps.iter().map(|sm| (sm.shelter_x, sm.shelter_y)).collect::<Vec<_>>();
        let mut open_queue = BinaryHeap::new();
        open_queue.push((
                Reverse(submaps.iter().enumerate().map(|(i, sm)|
                        heuristic[i][sm.idx(sm.robot_x, sm.robot_y)]).max().unwrap()),
                Reverse(0),
                init_robots));
        let mut seen_robots = HashSet::new();

        while let Some((_, Reverse(dist), robots)) = open_queue.pop() {
            if !seen_robots.insert(robots.clone()) { continue; }
            if robots == shelters { return dist; }

            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let mut robots2 = robots.clone();
                let mut h = 0;
                for (i, (x, y)) in robots2.iter_mut().enumerate() {
                    let (x2, y2) = match dir  {
                        Dir::Up => (*x, *y - 1),
                        Dir::Down => (*x, *y + 1),
                        Dir::Left => (*x - 1, *y),
                        Dir::Right => (*x + 1, *y),
                    };
                    if !submaps[i].is_wall(x2, y2) {
                        *x = x2;
                        *y = y2;
                    }

                    h = std::cmp::max(h, heuristic[i][submaps[i].idx(*x, *y)]);
                }
                open_queue.push((Reverse(dist + 1 + h), Reverse(dist + 1), robots2));
            }
        }
        unreachable!()
    }).product::<usize>()
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let maps = parse(&puzzle_input);
    println!("{}", part1(&maps));
    println!("{}", part2(&maps));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_part1() {
        assert_eq!(48384, part1(&parse(EX)));
    }

    #[test]
    fn test_part2() {
        assert_eq!(21 * 16 * 34, part2(&parse(EX)));
    }
}
