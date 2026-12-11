use std::{fs::read_to_string, time::Instant};

const MIN: i64 = i64::MIN;
const MAX: i64 = i64::MAX;
type Range = (i64, i64); // [min, max]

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

fn reverse_exec_op(op: &Op, set: &Range) -> Range {
    match op {
        Op::AccPlusNum(n) => (set.0 - n, set.1 - n),
        Op::NumMinusAcc(n) => (n - set.1, n - set.0),
    }
}

fn range(c: &Condition, truth: bool) -> Option<Range> {
    match (c, truth) {
        (Condition::Always, true) => Some((MIN, MAX)), // R
        (Condition::Always, false) => None,            // {}
        (Condition::BiggerThan(y), true) => Some((y + 1, MAX)), // [y+1, inf[
        (Condition::BiggerThan(y), false) => Some((MIN, *y)), // ]inf, y]
        (Condition::SmallerThan(y), true) => Some((MIN, y - 1)), // ]inf, y-1]
        (Condition::SmallerThan(y), false) => Some((*y, MAX)), // [y, inf[
    }
}

// doorsnede
fn clip(a: Range, b: Option<Range>) -> Option<Range> {
    let b = b?;
    let (l, r) = (a.0.max(b.0), a.1.min(b.1));

    if l <= r {
        return Some((l, r));
    } else {
        return None;
    }
}

fn reverse_exec(line: &Line, set: &[Range]) -> Vec<Range> {
    let wen_t = range(&line.when, true);
    let wen_f = range(&line.when, false);
    let mut out = Vec::with_capacity(set.len() * 2);

    for &set in set {
        let prev = reverse_exec_op(&line.op, &set);
        out.extend(clip(prev, wen_t));
        out.extend(clip(set, wen_f));
    }

    out.sort_unstable();

    let mut merged: Vec<Range> = Vec::with_capacity(out.len());
    // Merge overlapping/touching ranges
    for set in out {
        match merged.last_mut() {
            Some(last) => {
                if set.0 <= last.1 + 1 {
                    last.1 = last.1.max(set.1)
                } else {
                    merged.push(set);
                }
            }
            _ => merged.push(set),
        }
    }

    merged
}

fn main() {
    let start = Instant::now();

    let acc = 2026;
    let mut set = vec![(acc, acc)];

    let lines: Vec<Line> = read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(parse_line)
        .collect();

    println!("Input parsing: {:?}", start.elapsed());

    for line in lines.iter().rev() {
        set = reverse_exec(line, &set);
    }

    println!("Compute: {:?}", start.elapsed());

    let sum: i64 = set.iter().map(|(l, r)| r - l + 1).sum();

    println!("Sum: {} (in {:?})", sum, start.elapsed());
}
