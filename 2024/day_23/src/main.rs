
use std::fs;
use std::collections::HashMap;
use std::collections::HashSet;

use itertools::Itertools;

fn sort_3<'a> (t: (&'a str, &'a str, &'a str)) -> (&'a str, &'a str, &'a str) {
    let mut v = [t.0, t.1, t.2];
    v.sort();
    return (v[0], v[1], v[2]);
}

fn part1(connections: &HashMap<&str, HashSet<&str>>) -> usize {

    let mut parties: HashSet<(&str, &str, &str)> = HashSet::new();

    connections.iter()
        .for_each(|(a,from_a)|  {
            from_a.iter()
                .for_each(|b| { 
                    connections.get(b).unwrap().iter()
                        .filter(|from_bs| from_a.contains( *from_bs ))
                        .map(move |c| sort_3((a,b,c)) )
                        .for_each(|(a,b,c)| {parties.insert((a,b,c));});
                })
        });

    return parties.iter()
        .filter(|(a,b,c)| a.starts_with("t") || b.starts_with("t") || c.starts_with("t"))
        .count(); 
}

fn bron_kerbosch<'a>(r: &mut HashSet<&'a str>,
    p: &mut HashSet<&'a str>,
    x: &mut HashSet<&'a str>,
    g: &HashMap<&'a str, HashSet<&'a str>>,
    cliques: &mut Vec<HashSet<&'a str>>) {

    if p.is_empty() && x.is_empty() {
        cliques.push(r.clone());
        return;
    }

    while !p.is_empty() {
        let v: &'a str = *p.iter().next().unwrap();

        let mut new_r: HashSet<&'a str> = r.clone();
        new_r.insert(v);

        let mut new_p: HashSet<&'a str> = p.clone();
        new_p.retain(|x| g.get(v).unwrap().contains(x));

        let mut new_x: HashSet<&'a str> = x.clone();
        new_x.retain(|x| g.get(v).unwrap().contains(x));

        bron_kerbosch(&mut new_r, &mut new_p, &mut new_x, g, cliques);

        p.remove(v);
        x.insert(v);
    }

}


fn part2(connections: &HashMap<&str, HashSet<&str>>) -> String {

    let mut cliques: Vec<HashSet<&str>> = Vec::new();

    bron_kerbosch(&mut HashSet::new(),
        &mut connections.keys().into_iter().map(|x| *x).collect::<HashSet<&str>>(),
        &mut HashSet::new(), connections, &mut cliques);

    return cliques.iter().max_by(|x, y| x.len().cmp(&y.len())).unwrap().iter().sorted().join(",");
}


fn main() {
    let mut connections: HashMap<&str, HashSet<&str>> = HashMap::new();

    let input = fs::read_to_string("input").unwrap();
    input.lines()
        .map(|x| x.split_once("-").unwrap())
        .for_each(|(a,b)| { 
            connections.entry(a).or_default().insert(b);
            connections.entry(b).or_default().insert(a);
        });

    println!("Part 1: {}", part1(&connections));
    println!("Part 2: {}", part2(&connections));

}
