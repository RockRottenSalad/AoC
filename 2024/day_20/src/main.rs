use std::fs;
use std::collections::HashMap;
use std::collections::VecDeque;

fn bfs(map: &mut HashMap<(i32,i32), char>, start: &(i32, i32), end: &(i32, i32)) {
    let mut queue = VecDeque::from([*start]);
    let mut prev = HashMap::from([(*start, *start)]);

    let neighbours = |p: &(i32, i32), cheat: bool, map: &HashMap<(i32,i32), char>| -> Vec<(i32,i32)> {
        let offsets;
        match cheat {
            false => offsets = [(1,0),(-1,0),(0,1),(0,-1)].iter(),
            true => offsets = [(2,0),(-2,0),(0,2),(0,-2),(1,1),(-1,-1),(1,-1),(-1,1)].iter()
        }
        offsets.map(|(dr, dc)| (p.0 + dr, p.1 + dc))
            .filter(|x| map.contains_key(x))
            .collect()
    };

    while let Some(current) = queue.pop_front() {
        if current == *end {
            break;
        }
        for n in neighbours(&current, false, &map) {
            if !prev.contains_key(&n) {
                prev.insert(n, current);
                queue.push_back(n);
            }
        }
    }

    let mut queue: Vec<(i32,i32)> = Vec::new();

    let mut tmp = end;
    while *tmp != *start {
        queue.push(*tmp);
        map.insert(*tmp, '*');
        tmp = prev.get(tmp).unwrap();
    }
    queue.push(*start);
    map.retain(|_,v| *v == '*');

    let mut time: HashMap<(i32,i32), i32> = HashMap::new();
    let _ = queue.iter().rev().enumerate().for_each(|(t,p)| {time.insert(*p, t as i32);} );

    let mut result = 0;
    for current in &queue {
        for n in neighbours(&current, true, &map) {
            if time.contains_key(&n) {
                let cheat = *time.get(&n).unwrap() - *time.get(&current).unwrap() - 2;
                if cheat >= 100 {
                    result += 1;
                }
            }
        }
    }
    println!("Part 1: {result}");

    result = 0;
    for i in 0..queue.len() {
        let p1 @ (x1, y1) = queue[i];
        for p2 @ (x2, y2) in queue.iter() {
            if time.contains_key(&p1) && time.contains_key(&p2) {
                let dist = x1.abs_diff(*x2) + y1.abs_diff(*y2);
                let cheat = *time.get(&p2).unwrap() - *time.get(&p1).unwrap() - dist as i32;
                if dist <= 20 && cheat >= 100 { result += 1; }
            }
        }
    }
    println!("Part 2: {result}");
}

fn main() {
    let mut start: (i32, i32) = (-1,-1);
    let mut end: (i32, i32) = (-1,-1);

    let mut input = fs::read_to_string("input").unwrap()
        .lines().enumerate()
        .flat_map(|(r, l)|
            l.chars().enumerate().map(move |(c, ch)| ((r as i32, c as i32), ch)) )
        .filter(|(_, ch)| *ch != '#')
        .inspect(|(x, ch)| if *ch == 'S' {start = *x} else if *ch == 'E' {end = *x} )
        .collect::<HashMap<(i32,i32),char>>();

    if start == (-1,-1) || end == (-1,-1) {
        panic!("No bueno");
    }

    input.insert(start, '.');
    input.insert(end, '.');

    bfs(&mut input, &start, &end);
}

