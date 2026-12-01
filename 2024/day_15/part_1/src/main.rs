#![allow(dead_code)] 

use std::io::{BufRead, BufReader};
use std::fs::File;

#[derive(Debug, Copy, Clone)]
struct Point {
    row: i32,
    col: i32
}

impl Point {
    pub fn get_dir(ch: char) -> Point {
        match ch {
            '^' => return Point{row: -1, col:  0},
            '>' => return Point{row:  0, col:  1},
            'v' => return Point{row:  1, col:  0},
            '<' => return Point{row:  0, col: -1},
             _  => return Point{row:  0, col:  0}
        }
    }

    pub fn add(self: &mut Point, other: &Point) {
        self.row += other.row;
        self.col += other.col;
    }

    pub fn add_new(self: &Point, other: &Point) -> Point {
        Point{row: self.row + other.row, col: self.col + other.col}
    }
}

fn read_input(path: String) -> (Vec<Vec<char>>, Vec<char>, Point) {

    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let mut input: Vec<Vec<char>> = Vec::new();
    let mut robot_movements: Vec<char> = Vec::new();
    let mut robot_position = Point {row: 0, col: 0};

    let mut rows = 0;

    let mut done_reading_map = false;
    let mut robot_found = false;

    let mut parse_line = |str: &str| {
        if str.len() == 0 {
            done_reading_map = true;
            return;
        }

        match done_reading_map {
            true => str.chars().for_each(|ch| robot_movements.push(ch)),
            false => input.push(str.chars().collect())
        }

        if !robot_found {
            for (i, ch) in input.last().unwrap().iter().enumerate() {
                if *ch == '@' {
                    robot_position.row = rows;
                    robot_position.col = i as i32;
                    robot_found = true;
                    break;
                }
            }
        }
        rows += 1;
    };

    reader.lines().for_each(|l| parse_line( l.unwrap().trim() ));

    return (input, robot_movements, robot_position);

}

fn gps_coordinates(map: &Vec<Vec<char>>) -> usize {

    let mut result: usize = 0; 

    let rows = map.len();
    let cols = map.get(0).unwrap().len();

    for r in 0..rows {
        for c in 0..cols {
            match map[r][c] {
                'O' => result += 100 * r + c,
                 _ => {}
            }
        }
    }
    return result; 
}

fn part1(map: &mut Vec<Vec<char>>, robot_movements: &Vec<char>, mut robot_position: Point ) -> usize {

    let swap = |p1: &Point, p2: &Point, map: &mut Vec<Vec<char>>| {
        let tmp = map[p1.row as usize][p1.col as usize];
        map[p1.row as usize][p1.col as usize] = map[p2.row as usize][p2.col as usize];
        map[p2.row as usize][p2.col as usize] = tmp;
    };

    let mut crate_stack: Vec<Point> = Vec::new();
    let mut push_crates = |p: &Point, dir: &Point, map: &mut Vec<Vec<char>>| -> bool {
        crate_stack.clear();
        crate_stack.push(*p);

        let mut next_point = p.add_new(dir);

        while map[next_point.row as usize][next_point.col as usize] == 'O' {
            crate_stack.push(next_point);
            next_point.add(dir);
        } 

        // Should never in theory go out of bounds since there's walls all way round
        let next_tile = map[next_point.row as usize][next_point.col as usize]; 

        if next_tile != '.' {
            return false;
        }

        let mut prev = next_point;
        for (_i, c) in crate_stack.iter().rev().enumerate() {
            swap(&c, &prev, map);
            prev = *c;
        }

        return true;
    };


    for (_i, m) in robot_movements.iter().enumerate() {

        let dir = Point::get_dir(*m);
        let next_position = robot_position.add_new(&dir);

        let next_tile = map[next_position.row as usize][next_position.col as usize]; 
        match next_tile {
            '#' => continue,
            '.' => {swap(&robot_position, &next_position, map); robot_position = next_position;},
            'O' => { match push_crates(&robot_position, &dir, map) {
                true => robot_position = next_position,
                false => {}, 
            };},
            _  => panic!("wtf")
        }

    }

    return gps_coordinates(&map);

}

fn main() {

    let (mut map, robot_movements, robot_position) = read_input("input".to_string());
    println!("Part 1: {}", part1(&mut map, &robot_movements, robot_position.clone()));

}

