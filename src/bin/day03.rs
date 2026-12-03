fn parse() -> Vec<Vec<char>> {
    let mut map = Vec::new();
    let lines = std::io::stdin().lines(); 
    for line in lines {
        map.push(line.unwrap().trim().chars().collect());
    }
    return map
}


fn solve_part1(map: &Vec<Vec<char>>) -> usize {
    let mut num_squares: usize = 0;
    for (i, line) in map.iter().enumerate() {
        for (j, top_left) in line.iter().enumerate() {
            if *top_left != '#' {
                continue;
            }

            for (mut side, top_right) in line[j + 1 ..line.len()].iter().enumerate() {
                if *top_right != '#' {
                    continue;
                }

                side += 1;

                if i + side >= map.len() {
                    continue;
                }
                
                let bottom_left = map[i + side][j];
                let bottom_right = map[i + side][j + side];

                if bottom_left == '#' && bottom_right == '#' {
                    num_squares += 1
                } 
            }
        }
    }
    return num_squares;
}

fn solve_part2(map: &Vec<Vec<char>>) -> usize {
    let mut num_squares: usize = 0;
    for (i, line) in map.iter().enumerate() {
        for (j, top_left) in line.iter().enumerate() {
            if *top_left != '#' {
                continue;
            }
            for (v, top_right_line) in map[i .. map.len()].iter().enumerate(){
                for (mut h, top_right) in top_right_line[j + 1 ..line.len()].iter().enumerate() {
                    h += 1;

                    if *top_right != '#' {
                        continue;
                    }

                    if i + h >= map.len() || (j as i32) - (v as i32) < 0 {
                        continue;
                    }

                    if i+h+v >= map.len() || (j as i32) - (v as i32) + (h as i32) < 0 
                        || (j as i32) - (v as i32) + (h as i32) > map.len() as i32 {
                        continue;
                    }
                    
                    let bottom_left = map[i + h][j - v];
                    let bottom_right = map[i + h + v][j - v + h];

                    if bottom_left == '#' && bottom_right == '#' {
                        num_squares += 1
                    } 
                }
            }
        }
    }
    return num_squares;
}

fn main() {
    let map = parse();
    println!("Number of squares(part1): {}", solve_part1(&map));
    println!("Number of squares(part2): {}", solve_part2(&map));
}