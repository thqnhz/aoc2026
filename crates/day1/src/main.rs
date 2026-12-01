use std::collections::BTreeMap;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_path = "crates/day1/input.txt";
    let content = fs::read_to_string(file_path).expect("cannot read input.txt");
    let mut input = content.split('\n');

    let mut map = BTreeMap::<u64, usize>::new();

    while let Some(current) = input.next().map(|v| v.parse::<u64>()) {
        if let Ok(n) = current {
            map.entry(n).and_modify(|v| *v += 1).or_insert(1);
        }
    }

    let mut result_max: u64 = 1;
    let mut result_min: u64 = 1;
    for _ in 0..3 {
        let key_max = map.iter().max_by_key(|p| p.1).map(|(k, _)| k.clone()).unwrap();
        let key_min = map.iter().min_by_key(|p| p.1).map(|(k, _)| k.clone()).unwrap();
        result_max *= key_max;
        result_min *= key_min;
        map.remove_entry(&key_max);
        map.remove_entry(&key_min);
    }
    println!("Result max: {}", result_max);
    println!("Result min: {}", result_min);
    Ok(())
}
