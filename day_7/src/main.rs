use std::{collections::HashMap, fs::read_to_string};

type P = (i32, i32);
#[derive(Debug, Clone)]
enum Position {
    Coords { pos: P },
    From { delta: P, from: String },
    Between(String, String),
    ReverseBetween(String, String),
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

fn solve_for(positions: &HashMap<String, Vec<Position>>, key: &String, ori: &String) -> Option<P> {
    println!("Key: {}", key);

    let poses = positions.get(key).expect("Entry not found");
    for pos in poses {
        let result = match pos {
            Position::Coords { pos } => Some(*pos),
            Position::From { delta, from } => {
                if *from == *ori {
                    return None;
                }
                let from = solve_for(positions, &from, key)?;
                Some((from.0 + delta.0, from.1 + delta.1))
            }
            Position::Between(a, b) => {
                if *a == *ori || *b == *ori {
                    return None;
                }

                let a = solve_for(positions, &a, key)?;
                let b = solve_for(positions, &b, key)?;

                Some((a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2))
            }
            Position::ReverseBetween(b, c) => {
                if *b == *ori || *c == *ori {
                    return None;
                }

                let b = solve_for(positions, &b, key)?;
                let c = solve_for(positions, &c, key)?;

                Some((c.0 - 2 * (c.0 - b.0), c.1 - 2 * (c.1 - b.1)))
            }
        };

        if result.is_some() {
            return result;
        }
    }

    None
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let mut positions: HashMap<String, Vec<Position>> = HashMap::new();

    for line in input.lines() {
        let (key, val) = parse_line(line);

        if let Some(vals) = positions.get_mut(key) {
            vals.push(val);
        } else {
            positions.insert(key.to_string(), vec![val]);
        }
    }

    let mut to_insert = Vec::new();

    for (key, vals) in &positions {
        for val in vals {
            if let Position::Between(a, b) = val {
                let a_str = a.to_string();
                let b_str = b.to_string();

                if !positions.contains_key(&a_str) {
                    to_insert.push((
                        a_str,
                        vec![Position::ReverseBetween(key.clone(), b_str.clone())],
                    ));
                }
                if !positions.contains_key(&b_str) {
                    to_insert.push((
                        b_str,
                        vec![Position::ReverseBetween(key.clone(), a.to_string())],
                    ));
                }
            }
        }
    }

    positions.extend(to_insert);

    let pos = solve_for(&positions, &"X".to_string(), &"X".to_string()).unwrap();
    println!("Shovel is at: {},{}", pos.0, pos.1);
}
