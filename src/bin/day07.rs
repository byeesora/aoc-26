use std::collections::HashMap;

use std::fs::File;
use std::io::{BufRead, BufReader};

type Coords = (i32, i32);

const INPUT_PATH: &str = "/home/sora/projects/adventofcode/2026/inputs/day07.in";

#[derive(Debug)]
enum LocationType {
   IsAt(Coords),
   IsFrom(Coords, String),
   IsBetween(String, String),
}

fn parse_int_signed(s: &str) -> i32 { 
    s.trim().parse().unwrap()
}

fn parse() -> HashMap<String, LocationType> {
    let f = File::open(INPUT_PATH).expect("File open failed");
    let f = BufReader::new(f);
    let mut locs = HashMap::new();

    for line in f.lines() {
        let line = line.unwrap();
        let (point, rest) = line.split_once(" is ").unwrap();
        let point = point.trim().to_string();

        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(",").unwrap();

            locs.insert(
                point,
                LocationType::IsAt((
                    parse_int_signed(x),
                    parse_int_signed(y),
                )),
            );
        }
        else if let Some(coords) = rest.split_once(" from ") {
            let (coords_str, target) = coords;
            let (x, y) = coords_str.split_once(",").unwrap();

            locs.insert(
                point,
                LocationType::IsFrom(
                    (parse_int_signed(x), parse_int_signed(y)),
                    target.trim().to_string(),
                ),
            );
        }
        else if let Some(coords) = rest.strip_prefix("between ") {
            let (p1, p2) = coords.split_once(" and ").unwrap();

            locs.insert(
                point,
                LocationType::IsBetween(
                    p1.trim().to_string(),
                    p2.trim().to_string(),
                ),
            );
        }
        else {
            panic!("Invalid input format: {}", line);
        }
    }

    locs
}

fn get_coords(loc: &String, locs: &HashMap<String, LocationType>) -> Coords {
    if !&locs.contains_key(loc) {
        
    }

    match &locs[loc] {
        LocationType::IsAt(coord) => *coord,
        LocationType::IsFrom(coord, point) => {
            let (point_x, point_y) = get_coords(&point, locs);
            let (x, y) = coord;
            (x + point_x, y + point_y)
        }
        LocationType::IsBetween(point1, point2) => {
            let (point1_x, point1_y) = get_coords(&point1, locs);
            let (point2_x, point2_y) = get_coords(&point2, locs);
            ((point1_x + point2_x) / 2, (point1_y + point2_y) / 2)
        }
    }
}

fn main() {
    let locs = parse();
    println!("SHOVEL coords: {:?}", get_coords(&"SHOVEL".to_string(), &locs));
    println!("X coords: {:?}", get_coords(&"X".to_string(), &locs));

}