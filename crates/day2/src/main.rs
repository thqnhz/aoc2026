use std::{collections::HashMap, vec};

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let content = shared::read_file("crates/day2/input.txt".into());

    travel(content.clone());

    // NOTE: 2. For the furthest distance, the optimal path is to rearrange the input
    // NOTE:    to rrr...vvv...bbb...ggg...yyy...ooo... order
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut count_map = HashMap::<char, usize>::new();

    for ch in content.chars() {
        count_map.entry(ch).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut reordered: Vec<char> = Vec::with_capacity(content.len());
    for ch in order {
        if let Some((_, count)) = count_map.remove_entry(&ch) {
            reordered.append(&mut vec![ch; count]);
        }
    }

    let content = reordered.iter().collect();
    travel(content);

    Ok(())
}

fn travel(content: String) {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'].repeat(2);
    let mut result = 0u64;
    let mut last_index = 0usize;
    for target in content.chars() {
        for i in last_index + 1..waypoints.len() {
            if waypoints[i] == target {
                result += (i - last_index) as u64;
                last_index = i % (waypoints.len() / 2);
                break;
            }
        }
    };
    println!("{}", result);
}
