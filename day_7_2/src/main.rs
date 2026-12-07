use std::{collections::HashMap, fs::read_to_string};

type P = (i64, i64);
enum Position {
    Anchor(String, P),               // Name, pos
    Offset(String, P, String),       // Name, delta, base
    Between(String, String, String), // Name, a, b
}

fn parse_line(value: &str) -> Position {
    if value.contains("at") {
        let (a, rest) = value.split_once(" ").unwrap();
        let (_, b) = rest.split_once("at ").unwrap();
        let (x, y) = b.split_once(",").unwrap();

        return Position::Anchor(a.to_string(), (x.parse().unwrap(), y.parse().unwrap()));
    }
    if value.contains("from") {
        let mut iter = value.split(" ");
        let a = iter.next().unwrap();
        iter.next(); // is
        let (x, y) = iter.next().unwrap().split_once(",").unwrap();
        iter.next(); // from
        let b = iter.next().unwrap();

        return Position::Offset(
            a.to_string(),
            (x.parse().unwrap(), y.parse().unwrap()),
            b.to_string(),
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

        return Position::Between(a.to_string(), b.to_string(), c.to_string());
    }

    panic!("Bad input");
}

fn main() {
    let input = read_to_string("input.txt").unwrap();

    for line in input.lines() {
        let val = parse_line(line);
    }
}
