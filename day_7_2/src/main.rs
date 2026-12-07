use std::{collections::HashMap, fs::read_to_string};

type P = (i64, i64);
enum Position {
    Anchor(String, P),               // Name, pos
    Offset(String, P, String),       // Name, delta, base
    Between(String, String, String), // Name, a, b
}

#[derive(Debug, Clone)]
struct Equitation {
    coeffs: HashMap<String, i64>,
    rhs: P,
}
impl Equitation {
    pub fn new(coeffs: Vec<(String, i64)>, rhs: P) -> Self {
        let mut map = HashMap::new();
        for (name, coeff) in coeffs {
            *map.entry(name).or_insert(0) += coeff;
        }

        Self { coeffs: map, rhs }
    }

    pub fn from_rule(rule: Position) -> Self {
        let mut out = match rule {
            Position::Anchor(name, pos) => Self::new(vec![(name, 1)], pos), // A = pos
            Position::Offset(name, delta, from) => Self::new(vec![(name, 1), (from, -1)], delta), // A - B = delta
            Position::Between(name, a, b) => Self::new(vec![(name, 2), (a, -1), (b, -1)], (0, 0)), // 2C = A + B
        };
        out.normalize();
        out
    }

    pub fn normalize(&mut self) {
        // Get rid of zero coeffs
        self.coeffs.retain(|_, val| *val != 0);

        // find gcd
        let mut g = gcd(self.rhs.0, self.rhs.1);
        for val in self.coeffs.values() {
            g = gcd(g, *val)
        }

        // divide by gcd
        self.rhs = (self.rhs.0 / g, self.rhs.1 / g);
        for val in self.coeffs.values_mut() {
            *val = *val / g;
        }
    }

    pub fn eliminate(&mut self, other: &Equitation, name: &String) {
        let mut other = other.clone();
        let a = self.coeffs.get(name).unwrap();
        let b = other.coeffs.get(name).unwrap();
        let g = gcd(*a, *b);

        let m1 = b / g;
        let m2 = a / g;

        for val in self.coeffs.values_mut() {
            *val *= m1
        }
        for val in other.coeffs.values_mut() {
            *val *= m2
        }

        for (key, val) in other.coeffs.iter() {
            if let Some(value) = self.coeffs.get_mut(key) {
                *value -= val;
            } else {
                self.coeffs.insert(key.clone(), -val);
            }
        }

        self.rhs = (
            self.rhs.0 * m1 - other.rhs.0 * m2,
            self.rhs.1 * m1 - other.rhs.1 * m2,
        );

        self.normalize();
    }
}
struct Basis {
    rows: HashMap<String, Equitation>,
    order: Vec<String>,
}
impl Basis {
    fn new() -> Self {
        Self {
            rows: HashMap::new(),
            order: Vec::new(),
        }
    }

    fn reduce(&self, eq: &mut Equitation) {
        for pivot in &self.order {
            if eq.coeffs.contains_key(pivot) {
                let pivot_eq = self.rows.get(pivot).unwrap();
                eq.eliminate(pivot_eq, pivot);
            }
        }
    }
    fn insert(&mut self, pivot: String, eq: Equitation) {
        self.rows.insert(pivot.clone(), eq);
        self.order.push(pivot);
    }
}

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());

    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }

    a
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

fn insert_rule(rule: Position, target: String, basis: &mut Basis) {
    let mut eq = Equitation::from_rule(rule);

    basis.reduce(&mut eq);

    let pivot = eq
        .coeffs
        .keys()
        .find(|k| k.as_str() != target)
        .cloned()
        .or_else(|| {
            (eq.coeffs.len() == 1 && eq.coeffs.contains_key(&target)).then(|| target.clone())
        });

    if let Some(pivot) = pivot {
        basis.insert(pivot, eq);
    }
}

fn main() {
    let input = read_to_string("input.txt").unwrap();

    let target = "X";

    let mut basis = Basis::new();

    for line in input.lines() {
        insert_rule(parse_line(line), target.to_string(), &mut basis);
    }

    println!("Basis: {:?}", basis.rows);

    let tgt = basis.rows.get(target).unwrap();
    let coeff = tgt.coeffs.get(target).unwrap();
    let coords = (tgt.rhs.0 / coeff, tgt.rhs.1 / coeff);

    println!("Coords are: {},{}", coords.0, coords.1);
}
