fn step(s: &mut String, n: usize) {
    let slice = &s[n..=2 * n];
    s.push_str(&slice.chars().rev().collect::<String>());
}

fn main() {
    let mut seed = "mjncshkq".to_string();
    let len = 16;
    let start = 1405;

    let mut i = 0;
    while seed.len() < len + start {
        step(&mut seed, i);
        i += 1;
    }

    println!("Seed: {}", seed);

    let pas = &seed[start - 1..start + len - 1];

    println!("Pswd: {}", pas);
}
