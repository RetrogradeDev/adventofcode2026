use std::fs::read_to_string;

#[derive(Debug, Copy, Clone)]
pub enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn _compute(&self, value: u32) -> u32 {
        match self {
            Button::Append(a) => {
                if value == 0 {
                    return *a;
                }
                let mut p = 10;
                while p <= *a {
                    p *= 10;
                }
                value * p + a
            }
            Button::Mult(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace(a, b) => {
                // assumes single-digit a and b
                if value == 0 {
                    return if *a == 0 { *b } else { 0 };
                }
                let (mut x, mut place, mut out) = (value, 1u32, 0u32);
                while x > 0 {
                    let d = x % 10;
                    out += (if d == *a { *b } else { d }) * place;
                    place *= 10;
                    x /= 10;
                }
                out
            }
            Button::Oct => {
                let (mut x, mut place, mut out) = (value, 1u32, 0u32);
                while x > 0 {
                    out += (x % 8) * place;
                    place *= 10;
                    x /= 8;
                }
                out
            }
            Button::Bksp => value / 10,
        }
    }

    pub fn compute(&self, value: u32) -> u32 {
        let new = self._compute(value);

        if IS_PART_TWO && new > MAX as u32 {
            // more than 4 digits, bad microwave
            return value;
        }

        new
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

const IS_PART_TWO: bool = true;
const MAX: usize = 9999;
const USE_UNCHECKED: bool = true; // Disable if you are scared of unsafe even though it's safe

pub fn calculate(buttons: Vec<Button>) -> u32 {
    let mut seen = [false; MAX + 1];
    seen[0] = true;

    let mut todo = vec![0u32];
    let mut sum = 0;

    while let Some(val) = todo.pop() {
        for btn in &buttons {
            let n = btn.compute(val);

            // Compiler will handle this
            let is_seen = if USE_UNCHECKED {
                // SAFETY: this is only valid if `n` is always in bounds.
                unsafe { *seen.get_unchecked(n as usize) }
            } else {
                seen.get(n as usize).copied().unwrap_or(false)
            };

            if !is_seen {
                seen[n as usize] = true;
                todo.push(n);

                sum += n;
            }
        }
    }

    sum
}

pub fn read_input() -> Vec<Button> {
    let input = read_to_string("input.txt").unwrap();
    let buttons: Vec<Button> = input.split(" ").map(|b| Button::from(b)).collect();

    buttons
}
