use std::collections::{HashSet, VecDeque};

fn main() {
    let content = shared::read_file("crates/day5/input.txt".into());

    let buttons: Vec<&str> = content
        .split(' ')
        .map(|button| &button[1..button.len() - 1])
        .collect();

    let mut result: HashSet<u64> = HashSet::new();

    for i in 0..buttons.len() {
        for k in 0..buttons.len() {
            for l in 0..buttons.len() {
                result.insert(
                    proceed_button(
                        buttons[l],
                        proceed_button(buttons[k], proceed_button(buttons[i], "0".into())),
                    )
                    .parse::<u64>()
                    .unwrap(),
                );
            }
        }
    }
    println!("1. 3 button combinations: {}", result.iter().sum::<u64>());

    result.clear();

    // NOTE: Effectively looping over and over until queue is empty
    let mut queue = VecDeque::from(["0".to_string()]);
    while let Some(value) = queue.pop_front() {
        for &button in &buttons {
            let next = proceed_button(button, value.clone());

            let v = next.parse::<u64>().unwrap();
            if v >= 10000 {
                continue;
            }
            // Value not seen before, put it back to the queue for the next loop
            if result.insert(v) {
                queue.push_back(next);
            }
        }
    }

    println!(
        "2. Infinite button combinations (limit at 10K): {}",
        result.iter().sum::<u64>()
    )
}

fn proceed_button(button: &str, input: String) -> String {
    // NOTE: Case bksp (Delete right most digit)
    if button.contains('b') {
        if input.len() == 1 {
            return "0".to_string();
        }
        return input[..input.len() - 1].to_string();
    }
    // NOTE: Case oct (Parse to octal)
    if button.contains('o') {
        return format!("{:o}", input.parse::<u128>().unwrap()).to_string();
    }
    // NOTE: Case A->B (Swap A with B)
    if button.contains('-') {
        return input.replace(
            button.chars().nth(0).unwrap(),
            &button.chars().nth_back(0).unwrap().to_string(),
        );
    }
    // NOTE: Case *A (Multiply current with A) and /A (Divide current with A (round down))
    if button.contains('*') {
        let rhs = button
            .chars()
            .nth_back(0)
            .and_then(|v| v.to_digit(10))
            .unwrap() as u128;
        let result = rhs * input.parse::<u128>().unwrap();
        return result.to_string();
    }
    // NOTE: Case /A (Divide current with A (round down))
    if button.contains('/') {
        let rhs = button
            .chars()
            .nth_back(0)
            .and_then(|v| v.to_digit(10))
            .unwrap() as f64;
        let result = (input.parse::<u128>().unwrap() as f64 / rhs) as u128;
        return result.to_string();
    }
    // NOTE: Case A (Append A to current string)
    if input == "0" {
        return button.to_string();
    }
    return input + button;
}
