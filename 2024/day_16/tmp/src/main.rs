#![allow(dead_code)]

// 85396

use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;

mod p_tile;

#[derive(PartialEq, Debug, Clone, Copy)]
enum Direction {NORTH, EAST, SOUTH, WEST}
impl Direction {
    pub fn value(&self) -> (i32,i32) {
        match self { Direction::NORTH => (-1,0), Direction::EAST => (0,1), Direction::SOUTH => (1,0), Direction::WEST => (0,-1) }
    }
    pub fn rev(dir: (i32,i32)) -> Self {
        match dir { (-1,0) => Direction::NORTH, (0,1) => Direction::EAST, 
                    (1,0) => Direction::SOUTH, (0,-1) => Direction::WEST, 
                    _ => panic!("Unexpected dir")  
        }
    }

    pub fn index(&self) -> i32 {
        match self { Direction::NORTH => 0, Direction::EAST => 1, Direction::SOUTH => 2, Direction::WEST => 3 }
    }

    pub fn diff(&self, other: &Self) -> i32 {
        return match (self.index() - other.index()).abs() {
            0 => 0,
            1 | 3 => 1,
            2 => 2,
            _ => panic!("wtf")
        };
    }
}

#[derive(PartialEq)]
enum Tile {WALL, START, END, REINDEER, FREE, UNKNOWN}
impl Tile {
    pub fn value(ch: char) -> Self { 
        match ch { '#' => Tile::WALL, 'S' => Tile::START, 'E' => Tile::END, '.' => Tile::FREE, _ => panic!("Uknown ch {ch}")  }
    }
}

fn read_input(path: &str) -> (HashMap<(i32,i32), Tile>, (i32,i32), (i32,i32)) {

    let input = fs::read_to_string(path).unwrap();

    let find_char = |ch: char| -> (i32, i32) {
        input.lines().enumerate()
        .flat_map(|(r, l)| l.trim().chars().enumerate().map(move |(c,x)| ((r as i32, c as i32), x)))
        .find(|(_, x)| *x == ch ).unwrap().0
    };

    // Contains tuples with row, col and tile like so: ((i32, i32), Tile)
    let map = input.lines().enumerate()
        .flat_map(|(r, l)| l.trim().chars().enumerate().map(move |(c,x)| ((r, c), x)))
        .map(|((r, c), x)| ((r as i32, c as i32), Tile::value(x)))
        .filter(|(_, x)| *x != Tile::WALL).collect::<HashMap<(i32,i32), Tile>>();

    return (map, find_char('S'), find_char('E'));
}

fn part1(map: &HashMap<(i32,i32), Tile>, start: &(i32,i32), end: &(i32,i32)) -> i32 {

    let neighbours = |v: &(i32, i32), map: &HashMap<(i32,i32), Tile>| -> Vec<((i32,i32), Direction)> {
        return [-1,0,1].iter().flat_map( |r| [-1,0,1].iter()
                .map( move |c| (*r as i32, *c as i32) ))
            .filter(|(r,c)| (*r == 0 && *c != 0) || (*r != 0 && *c == 0) )
            .map(|(r,c)| ((v.0 + r, v.1 + c), Direction::rev((r,c))))
            .filter(|((r,c), _)| map.contains_key(&(*r,*c)))
            .collect::<Vec<_>>();
    };

    let mut next: Vec<((i32,i32), Direction)> = Vec::new();
    let mut scores: Vec<HashMap<(i32,i32), i32 >> = vec![HashMap::new(); 4];


    next.push( (*start, Direction::EAST) );
    scores[Direction::EAST.index() as usize].insert(*start, 0);

    while let Some((p, d)) = next.pop() {
        let score = scores[d.index() as usize].get(&p).unwrap().clone();

        for (np, nd) in neighbours(&p, &map) {
            let dir_diff = d.diff(&nd);
            let n_score = score + 1000 * dir_diff + 1;


            match scores[nd.index() as usize].get(&np).cloned() {
                None => { 
                    scores[nd.index() as usize].insert(np, n_score);
                    next.push((np, nd)); 
                },
                Some(s) if n_score < s => { 
                    scores[nd.index() as usize].insert(np, n_score);
                    next.push((np, nd)); 
                },
                _ => {}
            }

        }
    }

//    let mut visited: HashSet<(i32,i32)> = HashSet::new();

//    let mut seat = end;
//    while seat != start {
//        for n in 0..4 {
//            match prev[n].get(seat) {
//                Some(s) => if !visited.contains(s) {visited.insert(*s); seat = s; dbg!(s);},
//                None => break
//            }
//        }
//    }
//
//    println!("Part 2: {}", visited.len());



    return *scores.iter().flat_map(|x| x.get(&end) ).min().unwrap();
}

fn main() {
    let (map, start, end) = read_input("testing.txt");

    let part1 = part1(&map, &start, &end);
    println!("Part 1: {part1}");

}
