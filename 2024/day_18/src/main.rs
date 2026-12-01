
use std::collections::HashSet;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::fs;

fn out_of_bounds(p: &(i32,i32), dimensions: &(i32,i32)) -> bool {
    p.0 < 0 || p.1 < 0 || p.0 >= dimensions.0 || p.1 >= dimensions.1
}

fn bfs(walls: &HashSet<(i32,i32)>, dimensions: &(i32,i32)) -> i32 {

    // unvisited neighbours only
    let neighbours = |p: &(i32, i32),
                     walls: &HashSet<(i32,i32)>,
                     dimensions: &(i32,i32),
                     visited: &HashMap<(i32,i32), i32>| -> Vec<(i32,i32)> {
        [(1,0), (0,1), (-1,0), (0,-1)].iter()
            .map(|(r,c)| (r+p.0, c+p.1) )
            .filter(|(r,c)| !out_of_bounds(&(*r,*c), dimensions) && !walls.contains(&(*r,*c)) && !visited.contains_key(&(*r,*c)) )
            .collect::<Vec<(i32,i32)>>()
    };

    let goal = (dimensions.0-1, dimensions.1-1);

    let mut queue = VecDeque::from([(0,0)]);
    let mut steps = HashMap::from([ ((0,0), 0) ]);

    while let Some(p) = queue.pop_front() {
        if p == goal {
            return *steps.get(&p).unwrap();
        }

        for n in neighbours(&p, walls, dimensions, &steps) {
            queue.push_back(n);
            steps.insert(n, *steps.get(&p).unwrap() + 1);
        }
    }
    return -1;
}

fn main() {
    let mut simulate = 1024;
    let (rows, cols) = (71, 71);
    let input = fs::read_to_string("input").unwrap()
        .lines()
        .map(|x| x.split_once(",").unwrap() )
        .map(|(x,y)| (y.parse().unwrap(), x.parse().unwrap()))
        .collect::<Vec<(i32,i32)>>();

    let mut memory = input
        .iter().enumerate().filter(|(i,_)| *i < simulate)
        .map(|(_,p)| *p).collect::<HashSet<(i32,i32)>>();
    // 344
    println!("Part 1: {}", bfs(&memory, &(rows, cols)));

    memory.insert(input[simulate]);
    simulate += 1;
    while bfs(&memory, &(rows, cols)) != -1 {
        memory.insert(input[simulate]);
        simulate += 1;
    }
    // 46,18
    println!("Part 2: {},{}", input[simulate-1].1, input[simulate-1].0);
}

