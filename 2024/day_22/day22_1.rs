
use std::fs;

fn next(x: i64) -> i64 {
    let x = ((x * 64) ^ x) % 16777216;
    let x = ((x / 32) ^ x) % 16777216;
    let x = ((x * 2048) ^ x) % 16777216;

    return x;
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let input = input.lines().map(|x| x.parse::<i64>().unwrap()).collect::<Vec<i64>>;

    let mut sum = 0;
    for n in input {
        let mut secret = n;
        for _i in 0..2000 {
            secret = next(secret);
        }
        sum += secret;
    }

    println!("Result: {sum}");
}

