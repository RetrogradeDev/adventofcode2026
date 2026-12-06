use std::{collections::HashMap, fs::read_to_string};

const COORDS: [P; 3] = [(47, 30), (29, 59), (56, 35)];
const COORD_ID: u16 = 2026;

type P = (isize, isize);

fn apply(v: P, swap: bool, sx: isize, sy: isize) -> P {
    let (a, b) = if swap { (v.1, v.0) } else { v };
    (sx * a, sy * b)
}

fn sub_coords(a: P, b: P) -> P {
    (b.0 - a.0, b.1 - a.1)
}

fn main() {
    let mut nodes: HashMap<u16, Vec<u16>> = HashMap::new();

    let input = read_to_string("input.txt").expect("Failed to read input");
    for line in input.lines() {
        let (node, links) = line.trim().split_once('-').expect("invalid line");

        let node: u16 = node.trim().parse().expect("invalid id");
        let links: Vec<u16> = links
            .split(',')
            .map(|n| n.trim().parse().expect("invalid link"))
            .collect();

        for link in links.iter() {
            if let Some(link_node) = nodes.get_mut(&link) {
                if !link_node.contains(&node) {
                    link_node.push(node);
                }
            } else {
                nodes.insert(*link, vec![node]);
            }
        }

        if let Some(node) = nodes.get_mut(&node) {
            for link in links {
                if !node.contains(&link) {
                    node.push(link);
                }
            }
        } else {
            nodes.insert(node, links);
        }
    }

    let mut outer_nodes = vec![];
    let mut current_node = 0u16;

    for (key, val) in nodes.iter() {
        if val.len() < 2 || val.len() > 4 {
            panic!("not good");
        }
        if val.len() < 4 {
            outer_nodes.push(*key); // If we have only 2-3 links, we are on the outer shell
        }
        if val.len() == 2 {
            current_node = *key; // start in a random corner
        }
    }

    let mut prev = 0u16;
    let side_size = nodes.len().isqrt();
    let mut row = vec![vec![0; side_size]; side_size];

    // Place first row
    for i in 0..side_size {
        println!(
            "Running with current node {} and prev {}",
            current_node, prev
        );

        let next = nodes
            .get(&current_node)
            .unwrap()
            .iter()
            .filter(|&n| outer_nodes.contains(n))
            .filter(|&n| n != &prev)
            .next()
            .unwrap();

        row[0][i] = current_node;

        prev = current_node;
        current_node = *next;
    }

    let mut seen = vec![];

    for i in 1..side_size {
        let prev_row = row[i - 1].clone();
        seen.append(&mut prev_row.clone());
        for (j, val) in prev_row.iter().enumerate() {
            let next = nodes
                .get(&val)
                .unwrap()
                .iter()
                .filter(|&n| !seen.contains(n))
                .next()
                .unwrap();

            row[i][j] = *next;
        }
    }

    let get_coords_of_id = |id| {
        row.iter().enumerate().find_map(|(row, values)| {
            values
                .iter()
                .position(|&value| value == id)
                .map(|col| (col as isize, row as isize))
        })
    };

    let want12: P = sub_coords(COORDS[0], COORDS[1]);
    let want23: P = sub_coords(COORDS[1], COORDS[2]);
    let want31: P = sub_coords(COORDS[2], COORDS[0]);

    let c1: P = get_coords_of_id(1).unwrap();
    let c2: P = get_coords_of_id(2).unwrap();
    let c3: P = get_coords_of_id(3).unwrap();

    let local_d12: P = sub_coords(c1, c2);
    let local_d23: P = sub_coords(c2, c3);
    let local_d31: P = sub_coords(c3, c1);

    let mut found: Option<(bool, isize, isize)> = None;

    // Generate possible symetries
    for swap in [false, true] {
        for sign_x in [1, -1isize] {
            for sign_y in [1, -1isize] {
                let got12 = apply(local_d12, swap, sign_x, sign_y);
                let got23 = apply(local_d23, swap, sign_x, sign_y);
                let got31 = apply(local_d31, swap, sign_x, sign_y);

                if got12 == want12 && got23 == want23 && got31 == want31 {
                    found = Some((swap, sign_x, sign_y));
                    break;
                }
            }
        }
    }

    let (swap, sx, sy) = found.expect("no transform matched");
    let trans1 = apply(c1, swap, sx, sy);
    let shift = sub_coords(trans1, COORDS[0]);
    let t = apply(get_coords_of_id(COORD_ID).unwrap(), swap, sx, sy);

    let new = (t.0 + shift.0, t.1 + shift.1);

    println!("Coords: {},{}", new.0, new.1);
}
