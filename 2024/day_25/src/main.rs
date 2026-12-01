use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let get_heights = |t: char| -> Vec<(usize,usize,usize,usize,usize)> {
        input.split("\n\n").filter(|x| x.starts_with(t))
            .map(|x| x.lines() )
            .map(|x| ( 
                x.clone().filter(|l| l.chars().nth(0).unwrap() == '#').count()-1,
                x.clone().filter(|l| l.chars().nth(1).unwrap() == '#').count()-1,
                x.clone().filter(|l| l.chars().nth(2).unwrap() == '#').count()-1,
                x.clone().filter(|l| l.chars().nth(3).unwrap() == '#').count()-1,
                x.clone().filter(|l| l.chars().nth(4).unwrap() == '#').count()-1
            )).collect::<Vec<(usize,usize,usize,usize,usize)>>()
    }; 

    let key_fits = | key: &(usize,usize,usize,usize,usize),
                    lock: &(usize,usize,usize,usize,usize)| -> bool {
        key.0 + lock.0 <= 5 &&
        key.1 + lock.1 <= 5 && 
        key.2 + lock.2 <= 5 &&
        key.3 + lock.3 <= 5 &&
        key.4 + lock.4 <= 5
    };

    let locks = get_heights('#');
    let keys = get_heights('.');

    println!("Part 1: {}", 
        locks.iter().fold(0, |acc, l| {
            acc + ( keys.iter().fold(0, |acc2, k| { acc2 + (key_fits(k, l) as i32) }) )
        })
    );
}
