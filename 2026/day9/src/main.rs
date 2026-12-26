use std::collections::HashSet;
use std::io::{self, Read};

#[derive(Clone)]
struct Grid {
    height: usize,
    width: usize,
    tiles: Vec<char>,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Dir {
    Up, Down, Left, Right,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
}

impl std::ops::Not for Dir {
    type Output = Self;
    fn not(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

impl Grid {
    fn get(&self, x: usize, y: usize) -> char {
        self.tiles[y * self.width + x]
    }

    fn set(&mut self, x: usize, y: usize, ch: char) {
        self.tiles[y * self.width + x] = ch;
    }

    fn print_time(&self) -> usize {
        let mut sum = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let base = match self.get(x, y) {
                    '#' | '.' => 0,
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => panic!(),
                };
                sum += base * (1 + y + 1000 * x);

            }
        }
        sum
    }

    fn possible_tile_values(&self, x: usize, y: usize) -> Vec<char> {
        assert_eq!(self.get(x, y), '.');
        let mut required_dirs = Vec::new();
        let mut allowed_dirs = Vec::new();
        for dir in Dir::ALL {
            let (x2, y2) = match dir {
                Dir::Up if y > 0 => (x, y - 1),
                Dir::Down if y < self.height - 1 => (x, y + 1),
                Dir::Left if x > 0 => (x - 1, y ),
                Dir::Right if x < self.width - 1 => (x + 1, y),
                _ => continue,
            };
            let ch2 = self.get(x2, y2);
            if ch2 == '.' {
                allowed_dirs.push(dir);
            } else if Self::outgoing_dirs(ch2).contains(&!dir) {
                required_dirs.push(dir);
                allowed_dirs.push(dir);
            }
        }
        ['|', '7', 'F', '-', 'L', 'J'].into_iter().filter(|&ch| {
            let outgoing_dirs = Self::outgoing_dirs(ch);
            required_dirs.iter().all(|dir| outgoing_dirs.contains(dir)) &&
                outgoing_dirs.into_iter().all(|dir| allowed_dirs.contains(&dir))
        }).collect()
    }

    fn try_deduce_tile(&self, x: usize, y: usize) -> Option<char> {
        assert_eq!(self.get(x, y), '.');
        let possible_values = self.possible_tile_values(x, y);
        if possible_values.len() == 1 {
            Some(possible_values[0])
        } else {
            None
        }
    }

    fn deduce_tiles(&mut self) {
        // We could use a queue and seen set but this naive re-looping is fine
        let mut keep_going = true;
        while keep_going {
            keep_going = false;
            for y in 0..self.height {
                for x in 0..self.width {
                    if self.get(x, y) == '.' {
                        if let Some(ch) = self.try_deduce_tile(x, y) {
                            self.set(x, y, ch);
                            keep_going = true;
                        }
                    }
                }
            }
        }
    }

    fn outgoing_dirs(ch: char) -> Vec<Dir> {
        match ch {
            '#' => Vec::new(),
            '.' => vec![Dir::Up, Dir::Down, Dir::Left, Dir::Right],
            '|' => vec![Dir::Up, Dir::Down],
            '7' => vec![Dir::Left, Dir::Down],
            'F' => vec![Dir::Right, Dir::Down],
            '-' => vec![Dir::Left, Dir::Right],
            'L' => vec![Dir::Up, Dir::Right],
            'J' => vec![Dir::Up, Dir::Left],
            _ => panic!(),
        }
    }

    fn detect_loop(&self, start_x: usize, start_y: usize, seen: &mut HashSet<(usize, usize)>) -> Option<HashSet<(usize, usize)>> {
        let mut loop_cells = HashSet::new();
        let mut first_time = true;
        let mut x = start_x;
        let mut y = start_y;
        let mut dir = !Self::outgoing_dirs(self.get(x, y))[0];

        loop {
            if x == start_x && y == start_y && !first_time {
                assert!(Self::outgoing_dirs(self.get(x, y)).contains(&!dir));
                return Some(loop_cells);
            }
            first_time = false;
            if self.get(x, y) == '.' { return None; }
            if !seen.insert((x, y)) { return None; }
            let inserted = loop_cells.insert((x, y));
            assert!(inserted);

            assert!(Self::outgoing_dirs(self.get(x, y)).contains(&!dir), "{:?} !dir: {:?}", Self::outgoing_dirs(self.get(x, y)), !dir);
            dir = Self::outgoing_dirs(self.get(x, y)).into_iter().filter(|d| *d != !dir).next().unwrap();
            match dir {
                Dir::Up => y -= 1,
                Dir::Down => y += 1,
                Dir::Left => x -= 1,
                Dir::Right => x += 1,
            };
        }
    }

    fn count_loops(&self) -> (usize, bool) {
        let mut has_extra = false;
        let mut seen = HashSet::new();
        let mut loop_cells = HashSet::new();
        let mut num_loops = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                if seen.contains(&(x, y)) { continue; }
                let ch = self.get(x, y);
                if ch == '#' {
                    continue;
                } else if ch == '.' {
                    has_extra = true;
                }
                if let Some(cells) = self.detect_loop(x, y, &mut seen) {
                    num_loops += 1;
                    loop_cells.extend(cells);
                } else {
                    has_extra = true;
                }
            }
        }

        (num_loops, has_extra)
    }

    fn detect_path_end_unidirectional(&self, mut x: usize, mut y: usize, mut dir: Dir, seen: &mut HashSet<(usize, usize)>) -> (usize, usize) {
        loop {
            seen.insert((x, y));
            debug_assert_ne!(self.get(x, y), '#');
            if self.get(x, y) == '.' { return (x, y); }
            let outgoing_dirs = Self::outgoing_dirs(self.get(x, y));
            assert!(outgoing_dirs.contains(&!dir));
            dir = outgoing_dirs.into_iter().filter(|&d| d != !dir).next().unwrap();
            match dir {
                Dir::Up => y -= 1,
                Dir::Down => y += 1,
                Dir::Left => x -= 1,
                Dir::Right => x += 1,
            };
        }
    }

    fn detect_path_ends(&self, x: usize, y: usize, seen: &mut HashSet<(usize, usize)>) -> (usize, usize, usize, usize) {
        debug_assert!(self.detect_loop(x, y, &mut HashSet::new()).is_none());
        debug_assert_ne!(self.get(x, y), '.');
        debug_assert_ne!(self.get(x, y), '#');
        let outgoing_dirs = Self::outgoing_dirs(self.get(x, y));
        let (x1, y1) = self.detect_path_end_unidirectional(x, y, !outgoing_dirs[0], seen);
        let (x2, y2) = self.detect_path_end_unidirectional(x, y, !outgoing_dirs[1], seen);
        (x1, y1, x2, y2)
    }

    fn select_bifurcation_point(&self) -> Option<(usize, usize)> {
        let mut best_poss = usize::MAX;
        let mut best_x = 0;
        let mut best_y = 0;
        let mut seen = HashSet::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let ch = self.get(x, y);
                if ch == '.' || ch == '#' { continue; }
                if seen.contains(&(x, y)) { continue; } // Already checked this path
                let (x1, y1, x2, y2) = self.detect_path_ends(x, y, &mut seen);
                let delta = x1.max(x2) - x1.min(x2) + y1.max(y2) - y1.min(y2);
                assert_ne!(delta, 0);
                if delta == 1 {
                    for (x3, y3) in [(x1, y1), (x2, y2)] {
                        let poss = self.possible_tile_values(x3, y3).len();
                        if poss == 2 {
                            return Some((x3, y3));
                        }
                        if poss < best_poss {
                            best_poss = poss;
                            best_x = x3;
                            best_y = y3;
                        }
                    }
                }
            }
        }
        if best_poss != usize::MAX {
            return Some((best_x, best_y));
        }

        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == '.' {
                    let poss = self.possible_tile_values(x, y).len();
                    if poss == 2 {
                        return Some((x, y));
                    }
                    if poss < best_poss {
                        best_poss = poss;
                        best_x = x;
                        best_y = y;
                    }
                }
            }
        }
        if best_poss != usize::MAX {
            return Some((best_x, best_y));
        }

        None
    }
}

impl std::fmt::Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            if y != 0 { writeln!(f)?; }
            for x in 0..self.width {
                write!(f, "{}", self.get(x, y))?;
            }
        }
        Ok(())
    }
}

fn parse(puzzle_input: &str) -> Grid {
    let height = puzzle_input.lines().count();
    let width = puzzle_input.lines().next().unwrap().chars().count();
    let mut tiles = Vec::with_capacity(width * height);
    for line in puzzle_input.lines() {
        debug_assert_eq!(line.chars().count(), width);
        for ch in line.chars() {
            debug_assert!(match ch {
                '#' | '.' | '|' | '-' | 'F' | '7' | 'L' | 'J' => true,
                _ => false,
            });
            tiles.push(ch);
        }
    }
    Grid { height, width, tiles }
}

fn part1(grid: &mut Grid) -> usize {
    grid.deduce_tiles();
    grid.print_time()
}

struct BifurcationPoint {
    before_grid: Grid,
    x: usize,
    y: usize,
    remaining_possible: Vec<char>,
}

fn part2(mut grid: Grid) -> usize {
    let mut bifurcation_points: Vec<BifurcationPoint> = Vec::new();
    loop {
        grid.deduce_tiles();
        let (num_loops, has_extra) = grid.count_loops();
        if num_loops == 1 && !has_extra { return grid.print_time(); }
        let can_make_exactly_one_loop = (num_loops == 0 && has_extra) || (num_loops == 1 && !has_extra);
        let needs_backtrack = !can_make_exactly_one_loop;
        if !needs_backtrack && let Some((x, y)) =  grid.select_bifurcation_point() {
            let mut possibilities = grid.possible_tile_values(x, y);
            let ch = possibilities.pop().unwrap();
            bifurcation_points.push(BifurcationPoint {
                before_grid: grid.clone(), x, y, remaining_possible: possibilities });
            grid.set(x, y, ch);
        } else {
            let last_bifurcation_point = bifurcation_points.last_mut().unwrap();
            grid = last_bifurcation_point.before_grid.clone();
            let x = last_bifurcation_point.x;
            let y = last_bifurcation_point.y;
            let ch = last_bifurcation_point.remaining_possible.pop().unwrap();
            grid.set(x, y, ch);
            if last_bifurcation_point.remaining_possible.is_empty() {
                bifurcation_points.pop();
            }
        }
    }
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    let mut grid = parse(&puzzle_input);
    println!("{}", part1(&mut grid));
    println!("{}", part2(grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const EX2: &str = "F-7
|#|
L-J";

    const EX3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part1() {
        assert_eq!(290521, part1(&mut parse(EX1)));
        assert_eq!(50104, part1(&mut parse(EX2)));
        assert_eq!(1853455, part1(&mut parse(EX3)));
    }

    #[test]
    fn test_part2() {
        assert_eq!(662985, part2(parse(EX1)));
        assert_eq!(2663193, part2(parse(EX3)));
    }
}
