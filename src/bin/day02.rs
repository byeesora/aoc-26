use std::collections::HashMap;

fn solve1(input: String, checkpoints: Vec<char>) -> u32 {
    let mut distance = 0;
    let mut pos = 0;
    
    for c in input.trim().chars() {
        loop {
            pos = (pos + 1) % checkpoints.len();
            distance += 1;

            if checkpoints[pos] == c {
                break;
            }
        }
    }
    
    distance
}

fn calculate_distance(curr: char, new: char, checkpoints: &HashMap<char, u32>) -> u32 {
    let curr_dist = checkpoints.get(&curr).unwrap();
    let new_dist = checkpoints.get(&new).unwrap();

    if new_dist <= curr_dist {
        return 6 - curr_dist + new_dist;
    }
    else {
        return new_dist - curr_dist;
    }
}

fn solve2(input: String, checkpoints: HashMap<char, u32>) -> u32 {
    let mut reconstruct = Vec::new();
    let mut in_vec : Vec<char> = input.trim().chars().collect();
    let mut state = 'r';
    let mut distance = 0;

    loop {
        if in_vec.len() == 0 {
            break;
        }
        let mut max_distance = 0;
        let mut max = 'c';
        let mut max_index = 0;

        for (i, c) in in_vec.iter().enumerate() {
            let new_dist = calculate_distance(state, *c, &checkpoints);
            if new_dist > max_distance {
                max = *c;
                max_distance = new_dist;
                max_index = i;
            }
        }
        state = max;
        distance += max_distance;
        in_vec.remove(max_index);
        reconstruct.push(max);
    }
    return distance;
}


fn main() {
    let mut input = String::from(include_str!("../../inputs/day02.in"));
    let checkpoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    println!("Solution: {}", solve2(input, map));
}