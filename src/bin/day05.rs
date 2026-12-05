enum Buttons {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(String, String),
    Octal(),
    Bskp(),
}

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
                       .expect("Replace parsing error:")
            },
            Buttons::Octal() => i64::from_str_radix(&number.to_string(), 8).unwrap(),
            Buttons::Bskp() => number / 10
        }
    }
}

fn parse(input: &String) -> Vec<Buttons> {
    let mut vec = Vec::new();
    for split in input.split(' ') {

        if split.contains("oct") {
            vec.push(Buttons::Bskp());
            continue;
        }

        if split.contains("bskp") {
            vec.push(Buttons::Bskp());
            continue;
        }

        let operation: Vec<char> = split[1 .. split.len() - 1].chars().collect();

        match operation.len() {
            1 => vec.push(Buttons::Append(operation[0].to_string().parse().unwrap())),
            2 =>  {
                let operator = operation[0];
                let a = operation[1].to_digit(10).unwrap();

                if operator == '*' {
                    vec.push(Buttons::Multiply(a as i64))
                }
                else if operator == '/' {
                    vec.push(Buttons::Divide(a as i64))
                }
                else {
                    panic!("Well ... that wasnt supposed to happen");
                }
            }
            4 => {
                let a = operation[0].to_string();
                let b = operation[3].to_string();
                vec.push(Buttons::Replace(a, b))
            }
            _ => {panic!("operation size weird")}
        }
    }
    vec
}

fn main() {
    let s = String::from("[bksp] [2] [9] [0->4] [*9] [/2] [oct] [*6] [1->9]");

}