use std::fs::read_to_string;

#[derive(Debug, PartialEq)]
enum Condition {
    Always,
    BiggerThan(i64),
    SmallerThan(i64),
}

#[derive(Debug)]
enum Op {
    AccPlusNum(i64),
    NumMinusAcc(i64),
}

#[derive(Debug)]
struct Line {
    op: Op,
    when: Condition,
}

fn parse_op(input: &str) -> Op {
    if let Some((_, num)) = input.split_once(" + ") {
        return Op::AccPlusNum(num.parse().unwrap());
    } else {
        let (num, _) = input.split_once(" - ").expect("Invalid op");
        return Op::NumMinusAcc(num.parse().unwrap());
    }
}

fn parse_cond(input: &str) -> Condition {
    if input == "" {
        return Condition::Always;
    }
    if let Some((_, num)) = input.split_once(" < ") {
        return Condition::SmallerThan(num.parse().unwrap());
    } else {
        let (_, num) = input.split_once(" > ").expect("Invalid op");
        return Condition::BiggerThan(num.parse().unwrap());
    }
}

fn parse_line(line: &str) -> Line {
    let (_, line) = line.split_once(" = ").expect("Invalid input");
    let (op, cond) = line.split_once(" if ").unwrap_or((line, ""));
    let op = parse_op(op);
    let cond = parse_cond(cond);

    Line { op, when: cond }
}

fn is_cond(cond: &Condition, acc: &i64) -> bool {
    match cond {
        Condition::Always => true,
        Condition::BiggerThan(n) => acc > n,
        Condition::SmallerThan(n) => acc < n,
    }
}

fn reverse_exec_op(op: &Op, acc: &i64) -> i64 {
    match op {
        Op::AccPlusNum(n) => acc - n,
        Op::NumMinusAcc(n) => n - acc,
    }
}

fn reverse_exec(line: &Line, acc: &i64) -> Vec<i64> {
    let mut out = vec![];

    let prev = reverse_exec_op(&line.op, acc);
    if is_cond(&line.when, &prev) {
        out.push(prev);
    }
    if !is_cond(&line.when, &acc) {
        out.push(*acc);
    }

    out
}

fn main() {
    let acc = 2026;
    let mut possible = vec![acc];

    let lines: Vec<Line> = read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(parse_line)
        .collect();

    for (i, line) in lines.iter().rev().enumerate() {
        let current = possible.clone();
        for pos in &current {
            possible.extend(reverse_exec(line, pos));
        }
        possible.sort_unstable();
        possible.dedup();

        println!("Line {}: {}", i, possible.len());
    }

    println!("Acc: {}", acc);
    println!("Possible: {}", possible.len());
}
