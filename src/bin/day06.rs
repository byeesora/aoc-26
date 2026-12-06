use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

const INPUT_PATH: &str = "/home/sora/projects/adventofcode/2026/inputs/day06.in";

fn parse() -> HashMap<u32, Vec<u32>>{
    let f = File::open(INPUT_PATH).expect("File open failed: ");
    let f = BufReader::new(f);
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in f.lines() {
        let line = line.unwrap();

        let (from, rest) = line.split_once('-').unwrap();
        let from = from.parse::<u32>().unwrap();
        let rest: Vec<&str> = rest.split(',').collect();

        for to in rest {
            let to = to.parse::<u32>().unwrap();
            graph.entry(from).or_default().push(to);
            graph.entry(to).or_default().push(from);
        }
    }
    graph
}

fn solve_part1(graph: &mut HashMap<u32, Vec<u32>>) -> u32 {
    while graph.len() > 1 {
        let mut to_remove: Vec<u32> = Vec::new();

        for (key, value) in graph.iter() {
            if (2..4).contains(&value.len()) {
                to_remove.push(*key);
            }
        }

       for key in to_remove {
            let adjacents = &graph[&key].clone();
            for adjacent in adjacents{
                graph.get_mut(adjacent).unwrap().retain(|x| *x != key);
            }
            graph.remove(&key);
       } 
    }
    let (id, _) = graph.iter().next().unwrap();
    *id
}


fn main() {
    let mut graph = parse();
    println!("Element in the middle: {}", solve_part1(&mut graph));
}
