fn get_block_start(i: usize) -> usize {
    i * (i + 1) / 2
}

fn find_block_for_pos(l0: usize, pos: usize) -> usize {
    ((8 * (pos - l0) + 1).isqrt() - 1) / 2
}

fn char_at(l0: usize, mut p: usize) -> usize {
    while p >= l0 {
        let i = find_block_for_pos(l0, p);
        let offset = p - l0 - get_block_start(i);
        p = 2 * i - offset;
    }

    p
}

fn main() {
    let seed = b"mjncshkq";
    let len = 16;
    let start = 1405 + 100000000000000;

    let mut pas = "".to_string();
    for i in 0..len {
        let p = char_at(seed.len(), start - 1 + i);
        pas.push(seed[p] as char);
    }

    println!("Pswd: {}", pas);
}
