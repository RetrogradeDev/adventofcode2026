// Note: I did use AI generated code while optimizing for performance (replace table generation),
// however, I completed the solution and most optimizations myself so I decided it still fits my
// "no ai" rule

use std::fs::read_to_string;

const fn oct_dec(mut x: u32) -> u32 {
    let (mut out, mut place) = (0, 1);
    while x > 0 {
        out += (x % 8) * place;
        place *= 10;
        x /= 8;
    }
    out
}
const OCT_LO: [u16; 512] = {
    let mut t = [0u16; 512];
    let mut i = 0;
    while i < 512 {
        t[i] = oct_dec(i as u32) as u16;
        i += 1;
    }
    t
};
const OCT_HI: [u16; 20] = {
    // 9999 >> 9 = 19
    let mut t = [0u16; 20];
    let mut i = 0;
    while i < 20 {
        t[i] = oct_dec(i as u32) as u16;
        i += 1;
    }
    t
};

// AI GENERATED
fn build_replace(a: u32, b: u32) -> Button {
    let m = |d: u32| if d == a { b } else { d };
    let mut pad = Box::new([0u16; 100]);
    let mut nopad = Box::new([0u16; 100]);
    for x in 0..100u32 {
        pad[x as usize] = (m(x / 10) * 10 + m(x % 10)) as u16;
        nopad[x as usize] = if x < 10 {
            m(x)
        } else {
            m(x / 10) * 10 + m(x % 10)
        } as u16;
    }
    Button::Replace { pad, nopad }
}
// END AI GENERATED

#[derive(Debug)]
pub enum Button {
    Append(u32, u32), // a, p
    Mult(u32),
    Div(u32),
    Replace {
        pad: Box<[u16; 100]>,
        nopad: Box<[u16; 100]>,
    },
    Oct,
    Bksp,
}

impl Button {
    fn _compute(&self, value: u32) -> u32 {
        match self {
            Button::Append(a, p) => {
                if value == 0 {
                    return *a;
                }
                value * p + a
            }
            Button::Mult(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace { nopad, pad } => {
                if value < 100 {
                    nopad[value as usize] as u32
                } else {
                    nopad[(value / 100) as usize] as u32 * 100 + pad[(value % 100) as usize] as u32
                }
            }
            Button::Oct => {
                OCT_HI[(value >> 9) as usize] as u32 * 1000 + OCT_LO[(value & 511) as usize] as u32
            }

            Button::Bksp => value / 10,
        }
    }

    pub fn compute(&self, value: u32) -> u32 {
        let new = self._compute(value);

        if new > MAX as u32 {
            // more than 4 digits, bad microwave
            return value;
        } else {
            new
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
            return build_replace(
                str_to_num(iter.next().unwrap()),
                str_to_num(iter.next().unwrap()),
            );
        }

        // If it's none of the above, it's just [A]
        let a = str_to_num(value);
        // precompute p once
        let mut p = 10;
        while p <= a {
            p *= 10;
        }
        Self::Append(a, p)
    }
}

fn str_to_num(val: &str) -> u32 {
    val.parse().unwrap()
}

const MAX: usize = 9999;
const USE_UNCHECKED: bool = true; // Disable if you are scared of unsafe even though it's safe

pub fn calculate(buttons: &[Button]) -> u32 {
    let mut seen = [false; MAX + 1];
    seen[0] = true;

    let mut todo = Vec::with_capacity(MAX + 1);
    todo.push(0);
    let mut sum = 0;

    while let Some(val) = todo.pop() {
        for btn in buttons {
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
