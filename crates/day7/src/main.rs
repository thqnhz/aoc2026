use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let content = shared::read_file("crates/day7/input.txt".into());

    let lines: Vec<&str> = content.lines().collect();

    let mut known_locations: HashMap<&str, (i32, i32)> = HashMap::with_capacity(lines.len());
    let mut locations: HashSet<&str> = HashSet::new();

    let mut remaining = VecDeque::from(["SHOVEL"]);
    while let Some(current) = remaining.pop_front() {
        if known_locations.contains_key(current) {
            continue;
        }
        for &line in &lines {
            let split: Vec<&str> = line.split(' ').collect();
            if split.contains(&current) {
                // SHOVEL is -x,y from A
                if split.contains(&"from") {
                    let point = split.iter().nth_back(0).unwrap();
                    if let Some(reference) = known_locations.get(point) {
                        let delta: Vec<i32> = split.iter().nth(2).unwrap().split(',').map(|v| v.parse::<i32>().unwrap()).collect();
                        known_locations.insert(split[0], (reference.0 + delta[0], reference.1 + delta[1]));
                        continue;
                    }
                    if locations.insert(point) {
                        remaining.push_back(point);
                    }
                    if !remaining.contains(&split[0]) {
                        remaining.push_back(split[0]);
                    }
                // SHOVEL is between A and B
                } else if split.contains(&"between") {
                    let points: Vec<&str> = split.iter().enumerate().filter(|(i, _)| *i == 3 || *i == 5).map(|(_, v)| *v).collect();
                    if known_locations.contains_key(points[0]) && known_locations.contains_key(points[1]) {
                        let p1 = known_locations.get(points[0]).unwrap();
                        let p2 = known_locations.get(points[1]).unwrap();
                        known_locations.insert(
                            split[0],
                            ((p1.0 + p2.0) / 2,
                            (p1.1 + p2.1) / 2)
                        );
                        continue;
                    }
                    for point in &points {
                        if locations.insert(point) {
                            remaining.push_back(point);
                        }
                    }
                    if !remaining.contains(&split[0]) {
                        remaining.push_back(split[0]);
                    }
                // A is at X,Y
                } else if split.contains(&"at") {
                    let pos: Vec<i32> = split
                        .iter()
                        .nth_back(0)
                        .map(|l| l
                            .split(',')
                            .map(|v| v.parse::<i32>().unwrap())
                        ).unwrap().collect();
                    known_locations.insert(split[0], (pos[0], pos[1]));
                }
            }
        }
    }
    println!("Known location: {:?}", known_locations);

    println!("SHOVEL location: {:?}", known_locations.get("SHOVEL"));
}
