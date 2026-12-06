use std::{collections::HashMap, fs::read_to_string};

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

    // Peel the outer shells until we have only one remaining
    loop {
        let mut outer_nodes = vec![];

        for (key, val) in nodes.iter() {
            if val.len() < 2 || val.len() > 4 {
                panic!("not good");
            }
            if val.len() < 4 {
                outer_nodes.push(*key); // If we have only 2-3 links, we are on the outer shell
            }
        }

        println!(
            "Found {} nodes, {} outer nodes",
            nodes.len(),
            outer_nodes.len(),
        );

        // Peel the outer nodes off
        for node in outer_nodes {
            nodes.remove(&node);

            for links in nodes.values_mut() {
                links.retain(|link| link != &node);
            }
        }

        println!("Nodes remaining: {}", nodes.len());

        if nodes.len() == 1 {
            println!("Final node is: {}", nodes.keys().last().unwrap());
            break;
        }
    }
}
