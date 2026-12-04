fn is_empty(code: &String) -> bool {
    for l in code.chars() {
        if l != '?' {
            return false;
        }
    }

    true
}

fn find_barcode(code: String) -> usize {
    if is_empty(&code) {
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

const IS_PART_TWO: bool = true;
const INPUT: &str = "???
??b?
???
?o?o
??
?or???gg";

fn main() {
    let barcodes: Vec<String> = if IS_PART_TWO {
        vec![INPUT.replace("\n", "")]
    } else {
        INPUT.split("\n").map(|x| x.to_string()).collect()
    };

    let sum: usize = barcodes.into_iter().map(|b| find_barcode(b)).sum();

    println!("Total: {}", sum);
}
