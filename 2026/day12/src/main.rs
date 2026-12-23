use std::cmp::Reverse;
use std::collections::{HashMap, VecDeque, HashSet, BinaryHeap};
use std::io::{self, Read};

struct Map {
    width: usize,
    height: usize,
    recursive: Vec<char>,
    mundane: Vec<bool>,
}

impl Map {
    fn idx(&self, x: usize, y: usize) -> usize {
        self.width * y + x
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash, Ord, PartialOrd)]
enum Edge {
    Top, Right, Bottom, Left
}

impl Edge {
    const ALL: [Edge; 4] = [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left];
}

fn edge_location(edge: Edge, map: &Map) -> (usize, usize) {
    match edge {
        Edge::Top => (map.width / 2, 0),
        Edge::Right => (map.width - 1, map.height / 2),
        Edge::Bottom => (map.width / 2, map.height - 1),
        Edge::Left => (0, map.height / 2),
    }
}

type Path = HashMap<Edge, HashMap<Edge, u64>>;

fn calc_mundane_path_edge_to_edge(map: &Map, start_edge: Edge, finish_edge: Edge) -> Option<u64> {
    let (start_x, start_y) = edge_location(start_edge, map);
    let (finish_x, finish_y) = edge_location(finish_edge, map);

    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();
    queue.push_back((1, start_x, start_y));
    while let Some((dist, x, y)) = queue.pop_front() {
        if x == finish_x && y == finish_y { return Some(dist); }
        if map.mundane[map.idx(x, y)] { continue; }
        if !seen.insert((x, y)) { continue; }

        if x > 0 { queue.push_back((dist + 1, x - 1, y)); }
        if x < map.width - 1 { queue.push_back((dist + 1, x + 1, y)); }
        if y > 0 { queue.push_back((dist + 1, x, y - 1)); }
        if y < map.height - 1 { queue.push_back((dist + 1, x, y + 1)); }
    }
    None
}

fn calc_mundane_paths(maps: &HashMap<char, Map>) -> HashMap<char, Path> {
    let mut paths = HashMap::new();
    for (name, map) in maps {
        let mut path: Path = HashMap::new();
        for start_edge in Edge::ALL {
            for finish_edge in Edge::ALL {
                if start_edge >= finish_edge { continue; }
                if let Some(dist) = calc_mundane_path_edge_to_edge(map, start_edge, finish_edge) {
                    path.entry(start_edge).or_default().insert(finish_edge, dist);
                    path.entry(finish_edge).or_default().insert(start_edge, dist);
                }
            }
        }
        paths.insert(*name, path);
    }
    paths
}

fn calc_recursive_path_edge_to_edge(map: &Map, start_edge: Edge, finish_edge: Edge, last_paths: &HashMap<char, Path>) -> Option<u64> {
    let (start_x, start_y) = edge_location(start_edge, map);
    let (finish_x, finish_y) = edge_location(finish_edge, map);

    let mut queue: BinaryHeap<(Reverse<u64>, usize, usize, Edge)> = BinaryHeap::new();
    let mut seen = HashSet::new();
    queue.push((Reverse(0), start_x, start_y, start_edge));

    while let Some((Reverse(dist), x, y, edge)) = queue.pop() {
        if x == finish_x && y == finish_y && edge == finish_edge { return Some(dist); }
        if !last_paths[&map.recursive[map.idx(x, y)]].contains_key(&edge) { continue; }
        if !seen.insert((x, y, edge)) { continue; }

        if edge == Edge::Left && x > 0 { queue.push((Reverse(dist), x - 1, y, Edge::Right)); }
        if edge == Edge::Right && x < map.width - 1 { queue.push((Reverse(dist), x + 1, y, Edge::Left)); }
        if edge == Edge::Top && y > 0 { queue.push((Reverse(dist), x, y - 1, Edge::Bottom)); }
        if edge == Edge::Bottom && y < map.height - 1 { queue.push((Reverse(dist), x, y + 1, Edge::Top)); }

        for other_edge in Edge::ALL {
            if edge == other_edge { continue; }
            if let Some(step) = last_paths[&map.recursive[map.idx(x, y)]][&edge].get(&other_edge) {
                queue.push((Reverse(dist + step), x, y, other_edge));
            }
        }
    }
    None
}


fn calc_recursive_paths(maps: &HashMap<char, Map>, last_paths: HashMap<char, Path>) -> HashMap<char, Path> {
    let mut paths = HashMap::new();
    for (name, map) in maps {
        let mut path: Path = HashMap::new();
        for start_edge in Edge::ALL {
            for finish_edge in Edge::ALL {
                if start_edge >= finish_edge { continue; }
                if let Some(dist) = calc_recursive_path_edge_to_edge(map, start_edge, finish_edge, &last_paths) {
                    path.entry(start_edge).or_default().insert(finish_edge, dist);
                    path.entry(finish_edge).or_default().insert(start_edge, dist);
                }
            }
        }
        paths.insert(*name, path);
    }
    paths
}


fn parse(puzzle_input: &str) -> HashMap<char, Map> {
    puzzle_input.split("\n\n\n").map(|maps_input| {
        let mut maps_split = maps_input.split("\n\n");
        let name_input = maps_split.next().unwrap();
        assert!(name_input.starts_with("Room \""));
        assert!(name_input.ends_with("\":"));
        let name = name_input.chars().skip(6).next().unwrap();

        let recursive_input = maps_split.next().unwrap();
        let height = recursive_input.lines().count();
        let width = recursive_input.lines().next().unwrap().chars().count();

        let mut recursive = Vec::with_capacity(width * height);

        for line in recursive_input.lines() {
            assert_eq!(width, line.chars().count());
            for ch in line.chars() {
                recursive.push(ch);
            }
        }

        let mundane_input = maps_split.next().unwrap();
        assert!(maps_split.next().is_none());
        assert_eq!(height, mundane_input.lines().count());
        let mut mundane = Vec::with_capacity(width * height);
        for line in mundane_input.lines() {
            assert_eq!(width, line.chars().count());
            for ch in line.chars() {
                mundane.push(match ch {
                    '#' => true,
                    '.' => false,
                    _ => panic!(),
                });
            }
        }

        (name, Map { width, height, recursive, mundane })
    }).collect::<HashMap<_, _>>()
}

#[allow(dead_code)]
fn visualize_mundane_paths(mundane_paths: &HashMap<(Edge, Edge), u64>) -> &str {
    let horizontal = mundane_paths.contains_key(&(Edge::Left, Edge::Right));
    let vertical = mundane_paths.contains_key(&(Edge::Top, Edge::Bottom));
    let top_right = mundane_paths.contains_key(&(Edge::Top, Edge::Right));
    let top_left = mundane_paths.contains_key(&(Edge::Top, Edge::Left));
    let bottom_right = mundane_paths.contains_key(&(Edge::Bottom, Edge::Right));
    let bottom_left = mundane_paths.contains_key(&(Edge::Bottom, Edge::Left));
    if horizontal && vertical {
        assert!(top_right && top_left && bottom_right && bottom_left);
        "\u{2500}\u{253C}\u{2500}"
    } else if top_left && top_right && !(bottom_left || bottom_right) {
        "\u{2500}\u{2534}\u{2500}"
    } else if bottom_left && bottom_right && !(top_left || top_right) {
        "\u{2500}\u{252C}\u{2500}"
    } else if top_right && bottom_right && !(top_left || bottom_left) {
        " \u{251C}\u{2500}"
    } else if top_left && bottom_left && !(top_right || bottom_right) {
        "\u{2500}\u{2524} "
    } else if horizontal {
        "\u{2500}\u{2500}\u{2500}"
    } else if vertical {
        " \u{2502} "
    } else if top_left && bottom_right {
        "/ /"
    } else if top_right && bottom_left {
        "\\ \\"
    } else if top_left {
        "\u{2500}\u{2518} "
    } else if top_right {
        " \u{2514}\u{2500}"
    } else if bottom_left {
        "\u{2500}\u{2510} "
    } else if bottom_right {
        " \u{250C}\u{2500}"
    } else {
        "   "
    }
}

fn part1(puzzle_input: &str) -> u64 {
    let maps = parse(puzzle_input);
    let mut paths = calc_mundane_paths(&maps);

    for _ in 0..9 {
        paths = calc_recursive_paths(&maps, paths);
    }

    paths[&'T'][&Edge::Left][&Edge::Right] - 1
}

fn main() {
    let mut puzzle_input = String::new();
    io::stdin().read_to_string(&mut puzzle_input).unwrap();

    println!("{}", part1(&puzzle_input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[test]
    fn test_part1() {
        assert_eq!(19472200, part1(EX));
    }

    #[test]
    fn test_part2() {
        // FIXME
    }
}
