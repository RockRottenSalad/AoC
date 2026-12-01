
use std::fs;
use std::collections::HashMap;
use std::collections::VecDeque;

use itertools::Itertools;

fn bfs(map: &HashMap<(i32, i32), char>, start: &(i32, i32), goal_path: Vec<char>) -> Vec<char> {
    let mut result = Vec::new();
    let mut queue: VecDeque<(i32,i32)> = VecDeque::new();
    let mut prev: HashMap<(i32, i32), (i32, i32)> = HashMap::new();

    println!("PASS IS: {:?}", goal_path);

    let neighbours = |map: &HashMap<(i32, i32), char>, _p @ (y, x): &(i32, i32)| -> Vec<(i32, i32)> {
        [(1,0), (-1,0), (0,1), (0,-1)] .iter()
            .map(|(dy, dx)| (*dy + y, *dx + x))
            .filter(|x| map.contains_key(&x))
            .collect::<Vec<(i32, i32)>>()
    };

    let dir_switch = |_p1 @ (y1, x1): &(i32, i32), _p2 @ (y2, x2): &(i32, i32)| -> char {
        if y2 > y1 {
            return 'v';
        }else if y2 < y1 {
            return '^';
        }else if x2 > x1 {
            return '>';
        }else {
            return '<';
        }
    };

    let mut start = *start;
    let mut end;

    for goal in goal_path {
        queue.clear();
        prev.clear();
        end = None;

        queue.push_back(start);
        prev.insert(start, start);

        while let Some(current) = queue.pop_front() {

            if *map.get(&current).unwrap() == goal {
                end = Some(current);
                break;
            }

            for n in neighbours(map, &current) {
                if !prev.contains_key(&n) {
                    queue.push_back(n);
                    prev.insert(n, current);
                }
            }
        }

        if end.is_none() {
            panic!("BFS didn't find goal");
        }

        let end = end.unwrap();
        let mut current = end;

        while current != start {
            let next = prev.get(&current).unwrap();
            result.push( dir_switch(&next, &current) );
            current = *next;
        };
        result.push('A');

        start = end;
    }

    return result;
}

fn translate(map: &HashMap<(i32, i32), char>, start: &(i32,i32), buttons: &Vec<char>) -> Vec<char> {
    let mut translation = Vec::new(); 
    let mut location = *start;

    for b in buttons {
        match *b {
            '^' => location.0 -= 1,
            'v' => location.0 += 1,
            '>' => location.1 += 1,
            '<' => location.1 -= 1,
            'A' => translation.push(*map.get(&location).unwrap()),
            _ => panic!("translation error")
        };
    }

    return translation;
}

fn brute_force(numpad: &HashMap<(i32, i32), char>, dirpad: &HashMap<(i32, i32), char>, code: &Vec<char>) {
    let charset = ['^', 'v', '<', '>', 'A'];
    
    let mut shortest = usize::MAX;
    for x in vec!['^', 'v', '<', '>', 'A'].iter().map(|x| *x).combinations(5) {
        println!("{:?}", x);
        let result_a = translate(dirpad, &(0, 2), &x);
        let result = translate(dirpad, &(0, 2), &result_a);
        let result = translate(numpad, &(3, 2), &result);

        if result.len() == code.len() {
            let mut valid = true;
            let _ = code.iter().enumerate().inspect(|(i,v)| if result[*i] != **v {valid = false});

            if valid && result_a.len() < shortest {
                shortest = result_a.len();
            }
        }
    }

    println!("SHORTEST: {}", shortest);
}

fn complexity(code: &str, buttons: &Vec<char>) -> usize {
    let code = code.trim_start_matches("0").trim_end_matches("A").parse::<usize>().unwrap();

    println!("Len: {}", buttons.len());
    return buttons.len() * code;
}

fn main() {
    let input = fs::read_to_string("testing.txt").unwrap();

    let numpad = [ ((0,0), '7'), ((0,1), '8'), ((0,2), '9'),
        ((1,0), '4'), ((1,1), '5'), ((1,2), '6'),
        ((2,0), '1'), ((2,1), '2'), ((2,2), '3'),
        ((3,1), '0'), ((3,2), 'A')
    ].iter().map(|x| *x)
        .collect::<HashMap<(i32,i32), char>>();

    let dirpad = [            ((0,1), '^'), ((0,2), 'A'),
        ((1,0), '<'), ((1,1), 'v'), ((1,2), '>') 
    ].iter().map(|x| *x)
        .collect::<HashMap<(i32,i32), char>>();

    for line in input.lines() {
        let result = bfs(&numpad, &(3,2), line.trim().chars().collect());
        let result = bfs(&dirpad, &(0,2), result);
        let result = bfs(&dirpad, &(0,2), result);

        println!("{:?}", result.len());

        println!("Part 1.1: {}", complexity(line, &result));

        brute_force(&numpad, &dirpad, &line.trim().chars().collect());
        break;
    }

}
