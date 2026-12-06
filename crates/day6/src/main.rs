use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let content = shared::read_file("crates/day6/input.txt".into());

    let mut lights: HashMap<String, HashSet<String>> = HashMap::new();

    let instructions: Vec<&str> = content.split('\n').collect();
    for instruction in instructions {
        let split: Vec<&str> = instruction.split('-').collect();
        let id = split[0];
        let neighbors: Vec<String> = split[1].split(',').map(|s| s.to_string()).collect();

        for neighbor in &neighbors {
            lights
                .entry(id.to_string())
                .or_default()
                .insert(neighbor.clone());
            lights
                .entry(neighbor.clone())
                .or_default()
                .insert(id.to_string());
        }
    }

    let mut center = None;
    let mut min_distance = usize::MAX;

    for light in lights.keys() {
        let distances = bfs(&lights, light);
        if let Some(&max) = distances.values().max() {
            if max < min_distance {
                min_distance = max;
                center = Some(light);
            }
        }
    }
    println!("1. Center ID: {center:?}");
}

fn bfs(graph: &HashMap<String, HashSet<String>>, start: &str) -> HashMap<String, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::from([start.to_string()]);

    distances.insert(start.to_string(), 0);
    while let Some(current) = queue.pop_front() {
        let current_distance = distances[&current];
        if let Some(neighbors) = graph.get(&current) {
            for neighbor in neighbors {
                if !distances.contains_key(neighbor) {
                    distances.insert(neighbor.clone(), current_distance + 1);
                    queue.push_back(neighbor.clone());
                }
            }
        }
    }

    distances
}
