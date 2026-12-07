use std::{collections::HashMap, fs::read_to_string};

type P = (i32, i32);
#[derive(Debug, Clone)]
enum Position {
    Coords { pos: P },
    From { delta: P, from: String },
    Between(String, String),
    ReverseBetween(String, String),
}

fn parse_line(value: &str) -> Vec<(&str, Position)> {
    if value.contains("at") {
        let (a, rest) = value.split_once(" ").unwrap();
        let (_, b) = rest.split_once("at ").unwrap();
        let (x, y) = b.split_once(",").unwrap();

        return vec![(
            a,
            Position::Coords {
                pos: (x.parse().unwrap(), y.parse().unwrap()),
            },
        )];
    }
    if value.contains("from") {
        let mut iter = value.split(" ");
        let a = iter.next().unwrap();
        iter.next(); // is
        let (x, y) = iter.next().unwrap().split_once(",").unwrap();
        iter.next(); // from
        let b = iter.next().unwrap();

        return vec![
            (
                a,
                Position::From {
                    delta: (x.parse().unwrap(), y.parse().unwrap()),
                    from: b.to_string(),
                },
            ),
            (
                b,
                Position::From {
                    delta: (-(x.parse::<i32>().unwrap()), -(y.parse::<i32>().unwrap())),
                    from: a.to_string(),
                },
            ),
        ];
    }
    if value.contains("between") {
        let mut iter = value.split(" ");
        let a = iter.next().unwrap();
        iter.next(); // is
        iter.next(); // between
        let b = iter.next().unwrap();
        iter.next(); // and
        let c = iter.next().unwrap();

        return vec![
            (a, Position::Between(b.to_string(), c.to_string())),
            (b, Position::ReverseBetween(a.to_string(), c.to_string())),
            (c, Position::ReverseBetween(a.to_string(), b.to_string())),
        ];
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
                    continue;
                }
                let Some(from) = solve_for(positions, &from, key) else {
                    continue;
                };
                Some((from.0 + delta.0, from.1 + delta.1))
            }
            Position::Between(a, b) => {
                if *a == *ori || *b == *ori {
                    continue;
                }

                let Some(a) = solve_for(positions, &a, key) else {
                    continue;
                };
                let Some(b) = solve_for(positions, &b, key) else {
                    continue;
                };

                Some((a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2))
            }
            Position::ReverseBetween(b, c) => {
                if *b == *ori || *c == *ori {
                    continue;
                }

                let Some(b) = solve_for(positions, &b, key) else {
                    continue;
                };
                let Some(c) = solve_for(positions, &c, key) else {
                    continue;
                };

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
        let list = parse_line(line);

        for item in list {
            let (key, val) = item;
            if let Some(vals) = positions.get_mut(key) {
                vals.push(val);
            } else {
                positions.insert(key.to_string(), vec![val]);
            }
        }
    }

    let pos = solve_for(&positions, &"X".to_string(), &"X".to_string()).unwrap();
    println!("Shovel is at: {},{}", pos.0, pos.1);
}
