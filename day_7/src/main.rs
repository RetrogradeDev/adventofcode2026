use std::{collections::HashMap, fs::read_to_string};

type P = (i32, i32);
enum Position {
    Coords { pos: P },
    From { delta: P, from: String },
    Between(String, String),
}

fn parse_line(value: &str) -> (&str, Position) {
    if value.contains("at") {
        let (a, rest) = value.split_once(" ").unwrap();
        let (_, b) = rest.split_once("at ").unwrap();
        let (x, y) = b.split_once(",").unwrap();

        return (
            a,
            Position::Coords {
                pos: (x.parse().unwrap(), y.parse().unwrap()),
            },
        );
    }
    if value.contains("from") {
        let mut iter = value.split(" ");
        let a = iter.next().unwrap();
        iter.next(); // is
        let (x, y) = iter.next().unwrap().split_once(",").unwrap();
        iter.next(); // from
        let b = iter.next().unwrap();

        return (
            a,
            Position::From {
                delta: (x.parse().unwrap(), y.parse().unwrap()),
                from: b.to_string(),
            },
        );
    }
    if value.contains("between") {
        let mut iter = value.split(" ");
        let a = iter.next().unwrap();
        iter.next(); // is
        iter.next(); // between
        let b = iter.next().unwrap();
        iter.next(); // and
        let c = iter.next().unwrap();

        return (a, Position::Between(b.to_string(), c.to_string()));
    }

    panic!("Bad input");
}

fn solve_for(positions: &HashMap<String, Position>, key: &String) -> P {
    println!("Key: {}", key);

    let pos = positions.get(key).expect("Entry not found");
    match pos {
        Position::Coords { pos } => *pos,
        Position::From { delta, from } => {
            let from = solve_for(positions, from);
            (from.0 + delta.0, from.1 + delta.1)
        }
        Position::Between(a, b) => {
            let a = solve_for(positions, a);
            let b = solve_for(positions, b);

            (a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2)
        }
    }
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let mut positions = HashMap::new();

    for line in input.lines() {
        let (key, val) = parse_line(line);
        positions.insert(key.to_string(), val);
    }

    let pos = solve_for(&positions, &"SHOVEL".to_string());
    println!("Shovel is at: {},{}", pos.0, pos.1);
}
