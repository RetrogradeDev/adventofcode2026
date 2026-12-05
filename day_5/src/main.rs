use std::{collections::HashSet, fs::read_to_string};

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    pub fn compute(&self, value: u32) -> u32 {
        match self {
            Button::Append(a) => string_to_num(format!("{}{}", value, a)),
            Button::Mult(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace(a, b) => {
                string_to_num(value.to_string().replace(&a.to_string(), &b.to_string()))
            }
            Button::Oct => string_to_num(format!("{:o}", value)),
            Button::Bksp => value / 10,
        }
    }
}

impl From<&str> for Button {
    // Horribly inefficient code but it works and I'm lazy
    fn from(value: &str) -> Self {
        let value = value.strip_circumfix("[", "]").unwrap();

        if value == "oct" {
            return Self::Oct;
        }
        if value == "bksp" {
            return Self::Bksp;
        }
        if value.starts_with("*") {
            return Self::Mult(str_to_num(value.get(1..).unwrap()));
        }
        if value.starts_with("/") {
            return Self::Div(str_to_num(value.get(1..).unwrap()));
        }
        if value.contains("->") {
            let mut iter = value.split("->");
            return Self::Replace(
                str_to_num(iter.next().unwrap()),
                str_to_num(iter.next().unwrap()),
            );
        }

        // If it's none of the above, it's just [A]
        return Self::Append(str_to_num(value));
    }
}

fn str_to_num(val: &str) -> u32 {
    val.parse().unwrap()
}
fn string_to_num(val: String) -> u32 {
    val.parse().unwrap()
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let buttons: Vec<Button> = input.split(" ").map(|b| Button::from(b)).collect();

    let mut seen = HashSet::new();
    seen.insert(0);

    for _ in 0..3 {
        let current: Vec<_> = seen.iter().copied().collect();

        for val in current {
            for btn in &buttons {
                seen.insert(btn.compute(val));
            }
        }
    }

    let sum: u32 = seen.iter().sum();
    println!("Sum: {}", sum);
}
