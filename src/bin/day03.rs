fn parse() -> Vec<Vec<char>> {
    let mut map = Vec::new();
    let lines = std::io::stdin().lines(); 
    for line in lines {
        map.push(line.unwrap().chars().collect());
    }
    return map
}


fn solve(map: &Vec<Vec<char>>) -> usize {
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


fn main() {
    let map = parse();
    println!("Number of squares: {}", solve(&map));
}