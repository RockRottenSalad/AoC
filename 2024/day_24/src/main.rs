
use std::fs;
use std::collections::HashMap;

#[derive(Copy,Clone,Debug,PartialEq,Eq,Hash)]
enum Operator {
    AND,
    OR,
    XOR
}

impl Operator {
    pub fn evaluate(&self, a: &Box<Node>, b: &Box<Node>, map: &HashMap<&str, Node>) -> bool {
        match self {
            Operator::AND => a.value(map) && b.value(map),
            Operator::OR  => a.value(map) || b.value(map),
            Operator::XOR => a.value(map) != b.value(map)
        }
    }
}

#[derive(Debug,PartialEq,Clone,Eq,Hash)]
enum Node<'a> {
    Unknown(&'a str),
    Literal(bool),
    BinaryExp(Box<Node<'a>>, Operator, Box<Node<'a>>)
}

impl Node<'_> {
    pub fn new_binary<'a>(s: &'a str) -> Node {
        let split_by;
        let op;
        if s.contains(" AND ") {
            split_by = " AND ";
            op = Operator::AND;
        }else if s.contains(" XOR ") {
            split_by = " XOR ";
            op = Operator::XOR;
        }else {
            split_by = " OR ";
            op = Operator::OR;
        }

        let (a, b) = s.split_once(split_by).unwrap();
        Node::BinaryExp( Box::new(Node::Unknown(a)), op, Box::new(Node::Unknown(b)))
    }

    pub fn value(&self, map: &HashMap<&str, Node>) -> bool {
        match self {
            Node::Literal(v) => *v,
            Node::BinaryExp(a, op, b) => op.evaluate(a, b, map),
            Node::Unknown(v) => (*map.get(*v).unwrap()).value(map)
        }
    }
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let (wires, operations) = input.split_once("\n\n").unwrap();

    let mut map = wires.lines()
        .map(|x| x.split_once(": ").unwrap())
        .map(|(a, b)| (a, Node::Literal(b.parse::<i32>().unwrap() != 0)))
        .collect::<HashMap<&str, Node>>();

    let extract_value = |ch: char, map: &HashMap<&str, Node>| -> u64 {
        map.iter()
            .filter(|(k,_)| k.starts_with(ch))
            .map(|(k,v)| (k.trim_start_matches(ch), v))
            .map(|(k,v)| (k.parse::<u32>().unwrap(), v))
            .fold(0, |acc, (k, v)| {
                acc + (2_u64.pow(k) * (v.value(map) as u64))
            })
    };

    operations.lines()
        .map(|x| x.split_once(" -> ").unwrap())
        .map(|(a,b)| (b, Node::new_binary(a)))
        .for_each(|(k,v)| {
            map.insert(k,v);
        });

    let keys = map.keys().map(|x| *x).collect::<Vec<&str>>();
    keys.iter().for_each(|k| {map.insert(k, Node::Literal(map.get(k).unwrap().value(&map)));} );

    println!("Part 1: {}", extract_value('z', &map));

}

