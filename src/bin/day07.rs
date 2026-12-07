use std::collections::HashMap;

use std::fs::File;
use std::io::{BufRead, BufReader};

type Coords = (i32, i32);

const INPUT_PATH: &str = "/home/sora/projects/adventofcode/2026/inputs/day07.in";

enum LocationType {
   IsAt(Coords),
   IsFrom(Coords, String),
   IsBetween(String, String),
}

fn parse_int_signed(s: &str) -> i32 { 
    println!("{s}");
    if s.contains("+") {
        s[1..].parse().unwrap()
    }
    else {
        let num = 0 - s[1..].parse::<i32>().unwrap();
        num
    }
}

fn parse() -> HashMap<String ,LocationType> {
    let f = File::open(INPUT_PATH).expect("File open failed: ");
    let f = BufReader::new(f);
    let mut locs: HashMap<String, LocationType> = HashMap::new();

    for line in f.lines() {
        let line = line.unwrap();
        let (point, _) = line.split_once(" ").unwrap();
        let point = point.trim().to_string();

        if line.contains("at") {
            let (_, coords)= line.split_once("at").unwrap();
            let (x, y) = coords.split_once(",").unwrap();
            locs.insert(point,
                LocationType::IsAt((parse_int_signed(x.trim()), 
                                                    parse_int_signed(y.trim()))));
        }
        else if line.contains("between") {
            let (_, coords)= line.split_once("between").unwrap();
            let (x, y) = coords.split_once("and").unwrap();
            locs.insert(point,
                LocationType::IsBetween(x.trim().to_string(), y.trim().to_string()));
        }
        else if line.contains("from") {
            let (_, rest) = line.split_once("is").unwrap();
            let (coords_str, to) = rest.split_once("from").unwrap();
            println!("{} {}",coords_str, to);
            let (x, y) = coords_str.split_once(",").unwrap();
            let coords = (parse_int_signed(x.trim()), parse_int_signed(y.trim()));

            locs.insert(point, LocationType::IsFrom(coords, to.trim().to_string()));
        }
        else {
            panic!("Invalid input format");
        }
    }
    locs
}

fn get_coords(loc: &String, locs: &HashMap<String, LocationType>) -> Coords {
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

}