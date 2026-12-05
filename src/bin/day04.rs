use std::{fs::File, io::{BufRead, BufReader, Read}};

const INPUT_PATH: &str = "/home/sora/projects/adventofcode/2026/inputs/day04.in";

fn parse() -> Vec<String> {
    let mut v : Vec<String> = Vec::new();
    let f = File::open(INPUT_PATH).expect("Open failed");
    let f = BufReader::new(f);
    for line in f.lines() {
       v.push(line.unwrap().trim().to_string()); 
    }
    v
}

fn check_if_repeat(pattern: &str, line: &str) -> bool {
    let mut slice: Vec<char> = pattern.chars().collect();
    let line: Vec<char> = line.chars().collect();
    let slice_count = slice.len();
    let line_count = line.len();
    let mut offset = 0;

    while offset * slice_count < line_count {
       for i in 0 .. slice_count{

            if i + slice_count*offset >= line_count {
                break;
            }

            let line_char = line[i + slice_count * offset];
            let slice_char = slice[i];

            if line_char != '?' && slice_char == '?' {
                slice[i] = line_char;
            }

            if line_char != slice_char && slice_char != '?' && line_char != '?' {
                return false;
            }

       }
       offset +=1;
    }

    true
}

fn solve(input: Vec<String>) -> usize {
    let mut instructions = 0;

    for line in input {
        for i in 0 .. line.len() {
            if check_if_repeat(&line[0 .. i + 1], &line) {
                instructions += i + 1;
                break;
            } 
        }
    }
    instructions
}

fn solve_part2(input: String) -> usize {
    let mut instructions = 0;

    for i in 0 .. input.len() {
        if check_if_repeat(&input[0 .. i + 1], &input) {
            instructions += i + 1;
            break;
        } 
    }
    instructions
}

fn main () {
    let input = parse();
    let mut input_part2 = include_str!("/home/sora/projects/adventofcode/2026/inputs/day04.in")
                            .to_string();

    input_part2.retain(|c| !c.is_ascii_whitespace());

    println!("Number of instructions (part 1): {}", solve(input));
    println!("Number of instructions (part 2): {}", solve_part2(input_part2));
}