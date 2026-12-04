fn is_empty(code: &str) -> bool {
    for l in code.chars() {
        if l != '?' {
            return false;
        }
    }

    true
}

fn find_barcode(code: &str) -> usize {
    if is_empty(code) {
        return 1;
    }

    let len = code.len();
    'outer: for p in 1..len + 1 {
        let mut pattern = vec!['?'; p];
        for (i, char) in code.chars().enumerate() {
            if char != '?' {
                if pattern[i % p] != '?' && pattern[i % p] != char {
                    continue 'outer; // I love you rust
                }
                pattern[i % p] = char;
            }
        }

        return p;
    }

    0
}

fn main() {
    let barcodes = "???
??b?
???
?o?o
??
?or???gg"
        .split("\n");

    let sum: usize = barcodes.map(|b| find_barcode(b)).sum();

    println!("Total: {}", sum);
}
