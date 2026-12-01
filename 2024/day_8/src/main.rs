#![allow(dead_code)] 

use std::io::{prelude::*, BufReader};
use std::fs::File;
use std::vec::{*};
use std::collections::HashMap;

#[derive(Debug)]
struct Point {
    row: i32,
    col: i32
}

impl Point {
    pub fn equals(&self, other: &Point) -> bool {
        return self.row == other.row && self.col == other.col;
    }

    pub fn out_of_bounds(&self, bounds: &Point) -> bool {
        return self.row < 0 || self.col < 0 || self.row >= bounds.row || self.col >= bounds.col;
    }

    pub fn offset(&self, other: &Point) -> Point {
        return Point {row: self.row + (self.row - other.row), col: self.col + (self.col - other.col)};
    }

    pub fn get_offset(&self, other: &Point) -> Point {
        return Point {row: (self.row - other.row), col: (self.col - other.col)};
    }

    pub fn add(&self, other: &Point) -> Point{
        return Point {row: self.row + other.row, col: self.col + other.col};
    }
}


// map maps frequency to list of locations over all antennas with that frequency
// input contains the input file as a 2D vec
// bounds contains the amounts of rows and the lengths of the columns
fn solve1(map: &mut HashMap<char, Vec<Point>>, input: &mut Vec<Vec<char>>, bounds: &Point) -> usize {
    let mut count: usize = 0;

    map.values().for_each(|antennas| {
        for current in antennas {
            for other in antennas {
                if other.equals(current) {
                    continue;
                }

                let offset = current.offset(other);
                if offset.out_of_bounds(bounds) {
                    continue;
                }

                if input[offset.row as usize][offset.col as usize] == '#' {
                    continue;
                }

                count += 1;
                input[offset.row as usize][offset.col as usize] = '#';
            }

        } 
    });

    return count;
}

fn solve2(map: &mut HashMap<char, Vec<Point>>, input: &mut Vec<Vec<char>>, bounds: &Point) -> usize {

    let mut count: usize = 0;

    map.values().for_each(|antennas| {
        for current in antennas {
            for other in antennas {
                if other.equals(current) {
                    continue;
                }

                if input[current.row as usize][current.col as usize] != '#' {
                    count += 1;
                    input[current.row as usize][current.col as usize] = '#';
                }

                let offset_per_tick = current.get_offset(other);

                let mut offset = current.add(&offset_per_tick);
                while !offset.out_of_bounds(bounds) {
                    if input[offset.row as usize][offset.col as usize] == '#' {
                        offset = offset.add(&offset_per_tick);
                        continue;
                    }

                    count += 1;
                    input[offset.row as usize][offset.col as usize] = '#';
                }

            }

        } 
    });

    return count;
}

fn main() {
    let file = File::open("input").unwrap();
    let mut reader = BufReader::new(file);

    let mut input: Vec<Vec<char>> = Vec::new();
    let mut map: HashMap<char, Vec<Point>> = HashMap::new();

    let mut row_number: i32 = 0;
    let mut col_number: i32 = 0;

    let parse_line = |l : Result<String, std::io::Error>| {
        input.push(Vec::new());

        for ch in l.unwrap().chars() {
            input.last_mut().unwrap().push(ch);

            if ch != '.' {
                if !map.contains_key(&ch) {
                    map.insert(ch, Vec::new());
                }
                map.get_mut(&ch).unwrap().push(Point {row: row_number, col: col_number});
            }
            col_number += 1;
        }

        col_number = 0;
        row_number += 1;
    };

    reader.by_ref().lines().for_each(parse_line);

    let _ = reader.rewind();
    {
        let mut buffer : String = String::new();
        col_number = reader.read_line(&mut buffer).unwrap() as i32 - 1;
    }

    let part1 = solve1(&mut map, &mut input.clone(), &Point {row: row_number, col: col_number});
    let part2 = solve2(&mut map, &mut input.clone(), &Point {row: row_number, col: col_number});

    println!("part 1: {part1}");
    println!("part 2: {part2}");
}

