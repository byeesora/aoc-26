use std::collections::{HashMap, HashSet};

#[derive(Debug)]
enum Buttons {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(String, String),
    Octal(),
    Bskp(),
}

const AOC_INPUT: &str = "[bksp] [2] [9] [0->4] [*9] [/2] [oct] [*6] [1->9]";

impl Buttons {
    fn execute(&self, number: i64) -> i64 {
        match self {
            Buttons::Append(x) => number * 10 + x,
            Buttons::Multiply(x) => number * x,
            Buttons::Divide(x) => number / x,
            Buttons::Replace(x, y) => {
                number.to_string()
                       .replace(x, y)
                       .parse()
                       .unwrap()
            },
            Buttons::Octal() => format!("{:o}", number).parse::<i64>().unwrap(),
            Buttons::Bskp() => number / 10
        }
    }
}

fn parse(input: &String) -> Vec<Buttons> {
    let mut vec = Vec::new();

    for split in input.split_whitespace() {
        let split = &split[1..split.len() - 1];

        match split.as_bytes() {
            b"bksp" => vec.push(Buttons::Bskp()),
            b"oct" => vec.push(Buttons::Octal()),
            &[a] => {
                vec.push(Buttons::Append((a as char).to_digit(10).unwrap() as i64));
            }
            &[operator, a] => {
                let a = (a as char).to_digit(10).unwrap() as i64;

                match operator as char {
                    '*' => vec.push(Buttons::Multiply(a)),
                    '/' => vec.push(Buttons::Divide(a)),
                    _ => panic!("Unknown operator: {operator}"),
                }
            }
            &[a, b'-', b'>', b] => {
                vec.push(Buttons::Replace((a as char).to_string(), (b as char).to_string()));
            }
            _ => panic!("Unexpected operation format"),
        }
    }
    vec
}

fn solve(buttons: &Vec<Buttons>) -> i64 {
    let mut nums : HashMap<i64, &[&Buttons]>= HashMap::new();
    let mut combinations: Vec<Vec<&Buttons>> = Vec::new();

    for x in buttons {
        for y in buttons {
            for z in buttons {
                combinations.push(vec![z, y, x])
            }
        }
    }

    for vec in &combinations {
        for i in 1 .. 4 {
            let slice = &vec[0 .. i];
            let mut num = 0;
            for button in slice {
                num = button.execute(num);
            }
            if !nums.contains_key(&num) {
                nums.insert(num, slice);
            }
        }
    }
    
    nums.keys().into_iter().sum()
}

fn solve_part2(buttons: &Vec<Buttons>) -> i64 {
    let mut nums : HashSet<i64>= HashSet::new();
    let mut changed = true;
    nums.insert(0);

    while changed {
        let mut new_numbers: HashSet<i64>= HashSet::new();
        changed = false;
        for num in nums.iter().collect::<Vec<&i64>>() {
            for button in buttons {
                let n = button.execute(*num);
                if !new_numbers.contains(&n) && !nums.contains(&n) && n < 10000 {
                    new_numbers.insert(n);
                    changed = true;
                }
            }
        }
        nums.extend(new_numbers);
    }
    nums.into_iter().sum()
}

fn main() {
    let s = String::from(AOC_INPUT);
    let buttons = parse(&s);
    println!("Sum of the different numbers(part 1): {}", solve(&buttons));
    println!("Sum of the different numbers(part 2): {}", solve_part2(&buttons));
}