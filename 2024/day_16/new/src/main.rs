#![allow(dead_code)]

// 85396

use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use p_tile::TileWithPriority;

mod p_tile;

#[derive(PartialEq, Debug)]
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

}

#[derive(PartialEq, Copy, Clone)]
enum Tile {WALL, START, END, REINDEER, FREE, UNKNOWN}
impl Tile {
    pub fn value(ch: char) -> Self { 
        match ch { '#' => Tile::WALL, 'S' => Tile::START, 'E' => Tile::END, '.' => Tile::FREE, _ => panic!("Uknown ch {ch}")  }
    }
}

fn read_input(path: &str) -> (HashMap<(i32,i32,i32), Tile>, (i32,i32), (i32,i32)) {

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
        .filter(|(_, x)| *x != Tile::WALL)
        .flat_map(|((r,c),x)| [0,1,2,3].iter().map(move |d| ((r,c,*d as i32), x)  ))
            .collect::<HashMap<(i32,i32,i32), Tile>>();

    return (map, find_char('S'), find_char('E'));
}

fn part1(map: HashMap<(i32,i32,i32), Tile>, start: (i32,i32), end: (i32,i32)) -> i32 {

//    dbg!(&map.keys());
    let mut p_queue: BinaryHeap<Reverse<TileWithPriority>> = BinaryHeap::new();
    let mut dist: HashMap<(i32,i32,i32), i32> = HashMap::new();
    let mut prev: HashMap<(i32, i32, i32), (i32, i32, i32)> = HashMap::new();

    let mut direction: Direction; 

    let neighbours = |v: &(i32, i32, i32), map: &HashMap<(i32,i32,i32), Tile>, _p_queue: &BinaryHeap<Reverse<TileWithPriority>>| -> Vec<(i32,i32,i32)> {
        return [-1,0,1].iter().flat_map( |r| [-1,0,1].iter()
                .flat_map( move |c| [0,1,2,3].iter().map(move |d| (*r as i32, *c as i32, *d as i32 )))
            .filter(|(r,c,_d)| (*r == 0 && *c != 0) || (*r != 0 && *c == 0) )
            .map(|(r,c,d)| (v.0 + r, v.1 + c, d))
            .filter(|(r,c,d)| map.contains_key(&(*r,*c,*d)) /* && p_queue.iter().find(|x| x.0.pos == (*r,*c)) != None*/ ))
            .collect::<Vec<(i32,i32,i32)>>();
    };

    // cost from u to v
    let cost = |u: &(i32,i32,i32), v: &(i32,i32, i32)| {
        if v.2 != u.2 {
            return ((v.2 - u.2).abs() * 1000) + 1;
        }else {
            return 1;
        }
    };

    map.iter().for_each(|(k,_v)| {
        if k.0 != start.0 || k.1 != start.1 {
            dist.insert(*k, i32::MAX);
            p_queue.push( Reverse( TileWithPriority {pos: *k, prio: i32::MAX} ));
        }
    });

    dbg!(&map.keys());

    for n in 0..4 {
        dist.insert((start.0, start.1, n), 0);
        p_queue.push( Reverse(TileWithPriority {pos: (start.0, start.1, n), prio: 0}) );
        prev.insert((start.0, start.1, n), (start.0, start.1, n) );
    }

    while !p_queue.is_empty() {
        let u = p_queue.pop().unwrap().0.pos;

        //let parent = prev.get(&u).unwrap();

        let tmp = neighbours(&u, &map, &p_queue);
//        dbg!(&tmp);
//        dbg!(&u);
        for v in tmp{
            let alt = dist.get(&u).unwrap() + cost(&u, &v);
            if v.0 == end.0 && v.1 == end.1 {
                println!("ALT: {alt}")
            }
//            dbg!(&v);
            if alt < *dist.get(&v).unwrap() {
                dist.insert(v, alt);
                prev.insert(v, u);
                p_queue.push( Reverse( TileWithPriority {pos: v, prio: alt} ) );
            }
        }
    }

    //    dbg!(&dist);
    0
}

fn main() {
    let (map, start, end) = read_input("testing.txt");

    dbg!(start);
    dbg!(end);

    let result = part1(map, start, end);
    println!("{result}");

}
