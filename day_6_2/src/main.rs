use std::{collections::HashMap, fs::read_to_string};

const COORDS: [(isize, isize); 3] = [(11, 20), (10, 22), (12, 20)];
const COORD_ID: u16 = 7;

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

    println!("Rows: {:?}", row);

    let get_coords_of_id = |id| {
        row.iter().enumerate().find_map(|(row, values)| {
            values
                .iter()
                .position(|&value| value == id)
                .map(|col| (col as isize, row as isize))
        })
    };

    // blabla
    //
    let desired_dx12 = COORDS[1].0 - COORDS[0].0;
    let desired_dx23 = COORDS[2].0 - COORDS[1].0;
    let desired_dx31 = COORDS[0].0 - COORDS[2].0;

    let desired_dy12 = COORDS[1].1 - COORDS[0].1;
    let desired_dy23 = COORDS[2].1 - COORDS[1].1;
    let desired_dy31 = COORDS[0].1 - COORDS[2].1;

    let c1 = get_coords_of_id(1).unwrap();
    let c2 = get_coords_of_id(2).unwrap();
    let c3 = get_coords_of_id(3).unwrap();

    let local_dx12 = c2.0 - c1.0;
    let local_dx23 = c3.0 - c2.0;
    let local_dx31 = c1.0 - c3.0;

    let local_dy12 = c2.1 - c1.1;
    let local_dy23 = c3.1 - c2.1;
    let local_dy31 = c1.1 - c3.1;

    // Generate possible symetries
    for swap in [false, true] {
        for sign_x in [1, -1isize] {
            for sign_y in [1, -1isize] {
                let transformed_dx12 = if swap {
                    sign_x * local_dy12
                } else {
                    sign_x * local_dx12
                };
                let transformed_dx23 = if swap {
                    sign_x * local_dy23
                } else {
                    sign_x * local_dx23
                };
                let transformed_dx31 = if swap {
                    sign_x * local_dy31
                } else {
                    sign_x * local_dx31
                };

                let transformed_dy12 = if swap {
                    sign_y * local_dx12
                } else {
                    sign_y * local_dy12
                };
                let transformed_dy23 = if swap {
                    sign_y * local_dx23
                } else {
                    sign_y * local_dy23
                };
                let transformed_dy31 = if swap {
                    sign_y * local_dx31
                } else {
                    sign_y * local_dy31
                };

                if transformed_dx12 == desired_dx12
                    && transformed_dy12 == desired_dy12
                    && transformed_dx23 == desired_dx23
                    && transformed_dy23 == desired_dy23
                    && transformed_dx31 == desired_dx31
                    && transformed_dy31 == desired_dy31
                {
                    let tx = if swap { sign_x * c1.1 } else { sign_x * c1.0 };
                    let ty = if swap { sign_y * c1.0 } else { sign_y * c1.1 };
                    let shift_x = COORDS[0].0 - tx;
                    let shift_y = COORDS[0].1 - ty;

                    let c1 = get_coords_of_id(COORD_ID).unwrap();

                    let tx = if swap { sign_x * c1.1 } else { sign_x * c1.0 };
                    let ty = if swap { sign_y * c1.0 } else { sign_y * c1.1 };

                    let x = tx + shift_x;
                    let y = ty + shift_y;

                    println!("X: {}, Y: {}", x, y);
                }
            }
        }
    }
}
