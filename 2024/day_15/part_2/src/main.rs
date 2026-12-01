#![allow(dead_code)] 

use std::io::{BufRead, BufReader};
use std::fs::File;

#[derive(Debug, Copy, Clone)]
struct Point { row: i32, col: i32 }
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

    pub fn equals(self: &Point, other: &Point) -> bool {
        self.row == other.row && self.col == other.col
    }
}

struct WideCrate { left: Point, right: Point  }
impl WideCrate {
    pub fn new(ch: char, point: &Point) -> WideCrate {
        match ch {
            '[' => WideCrate{left: *point, right: Point{row: point.row, col: point.col + 1}},
            ']' => WideCrate{left: Point{row: point.row, col: point.col - 1}, right: *point},
            _ => panic!("Invalid box")
        }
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
                '[' => result += 100 * r + c,
                 _ => {}
            }
        }
    }
    return result; 
}

fn swap(map: &mut Vec<Vec<char>>, p1: &Point, p2: &Point) {
        let tmp = map[p1.row as usize][p1.col as usize];
        map[p1.row as usize][p1.col as usize] = map[p2.row as usize][p2.col as usize];
        map[p2.row as usize][p2.col as usize] = tmp;
}

fn push_crates_leftright(map: &mut Vec<Vec<char>>, c: WideCrate, dir: &Point, validate_run: bool) -> bool {

    let next: Point = match dir.col {
        1 => c.right.add_new(dir),
        -1 => c.left.add_new(dir),
        _ => panic!("Unexpected dir")
    };

    let next_tile = map[next.row as usize][next.col as usize];

    if next_tile == '#' {
        return false;
    }else if next_tile == '[' || next_tile == ']' {
        if !push_crates_leftright(map, WideCrate::new(next_tile, &next), dir, validate_run) {
            return false;
        }
    }

    if !validate_run {
        if dir.col == 1 {
            swap(map, &next, &c.right);
            swap(map, &c.left, &c.right);
        }else {
            swap(map, &next, &c.left);
            swap(map, &c.left, &c.right);
        }
    }

    return true;
}

fn push_crates_updown(map: &mut Vec<Vec<char>>, c: WideCrate, dir: &Point, validate_run: bool) -> bool {
    let left = c.left.add_new(dir);
    let left_tile = map[left.row as usize][left.col as usize];

    let right = c.right.add_new(dir);
    let right_tile = map[right.row as usize][right.col as usize];

    if left_tile == '#' || right_tile == '#' {
        return false;
    }

    if left_tile == '.' && right_tile == '.' {
        if !validate_run {
            swap(map, &c.left, &left);
            swap(map, &c.right, &right);
        }

        return true;
    }

    if left_tile == '[' || left_tile == ']'  {
        if !push_crates_updown(map, WideCrate::new(left_tile, &left), dir, validate_run) {
            return false;
        }
    }

    if map[right.row as usize][right.col as usize ] == '[' || map[right.row as usize][right.col as usize] == ']' {
        if !push_crates_updown(map, WideCrate::new(right_tile, &right), dir, validate_run) {
            return false;
        }
    }

    if !validate_run {
        swap(map, &c.left, &left);
        swap(map, &c.right, &right);
    }

    return true;
}

fn part2(map: &mut Vec<Vec<char>>, robot_movements: &Vec<char>, mut robot_position: Point ) -> usize {

    for r in 0..map.len() {
        for c in 0..map[0].len() {
            if map[r][c] == '@' {
                robot_position.row = r as i32;
                robot_position.col = c as i32;
                break;
            }
        }
    }


    let print_map = |map: &Vec<Vec<char>>| {
        for r in 0..map.len() {
            for c in 0..map[0].len() {
                print!("{}", map[r][c])
            }
            println!();
        }
        println!();
    };

    let mut prev: char = '_';
    for (_i, m) in robot_movements.iter().enumerate() {
        //println!("MOVE: {prev}");
        //print_map(map);
        prev = *m;

        let dir = Point::get_dir(*m);
        let next_position = robot_position.add_new(&dir);

        let next_tile = map[next_position.row as usize][next_position.col as usize]; 
        match next_tile {
            '#' => continue,
            '.' => {swap(map, &robot_position, &next_position); robot_position = next_position;},
            '@' => panic!("Robot is on next tile, this should not happen"),
            _ => { 
                let mut crates_moved: bool = false;
                if dir.col == 0 {
                    if push_crates_updown(map, WideCrate::new(next_tile, &next_position), &dir, true) {
                        crates_moved = push_crates_updown(map, WideCrate::new(next_tile, &next_position), &dir, false);
                    }
                }else {
                    if push_crates_leftright(map, WideCrate::new(next_tile, &next_position), &dir, true) {
                        crates_moved = push_crates_leftright(map, WideCrate::new(next_tile, &next_position), &dir, false);
                    }
                } 
                match crates_moved {
                    true => {swap(map,&robot_position,&next_position); robot_position = next_position},
                    false => {}, 
                };},
        }

    }

    println!("MOVE: {prev}");
    print_map(map);

    return gps_coordinates(&map);

}

fn make_part2_map(map: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut new_map: Vec<Vec<char>> = Vec::new();
    let rows = map.len();
    let cols = map.get(0).unwrap().len();

    for r in 0..rows {
        new_map.push(Vec::new());
        for c in 0..cols {
            match map[r][c] {
                'O' => {new_map[r].push('['); new_map[r].push(']')},
                '@' => {new_map[r].push('@'); new_map[r].push('.')}
                chr => {new_map[r].push(chr); new_map[r].push(chr)}
            }
        }
    }
    return new_map;
}

fn main() {

    let (mut map, robot_movements, robot_position) = read_input("input".to_string());

    map = make_part2_map(&map);

    println!("Part 2: {}", part2(&mut map, &robot_movements, robot_position.clone()));

}

