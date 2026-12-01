
use std::fs;
use regex::Regex;

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let (patterns, desired) = input.split_once("\n\n").unwrap();

    let desired = desired.lines().collect::<Vec<&str>>();

    let regex_str = format!("^({})+$", patterns.split(", ").fold(String::new(), |str, p| {str + p + "|"}) );
    let regex = Regex::new(&regex_str).unwrap();

    println!("{}",
        desired.iter().fold(0, |acc, l| {
            acc + regex.is_match(l) as i32
        }));


}
