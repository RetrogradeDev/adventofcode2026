use day_5::{calculate, read_input};
use std::time::Instant;

fn main() {
    let buttons = read_input();

    let start = Instant::now();

    let sum = calculate(&buttons);

    let end = start.elapsed();
    println!("Sum: {}, elapsed: {:?}", sum, end);
}
