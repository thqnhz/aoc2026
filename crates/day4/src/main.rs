use std::collections::HashMap;

fn main() {
    let content = shared::read_file("crates/day4/input.txt".into());

    let instructions = count_instruction(content.clone());
    println!("Instructions (1): {instructions}");

    let content = content.split('\n').collect::<Vec<_>>().concat();
    let instructions = count_instruction(content.clone());
    println!("Instructions (2): {instructions}");
}

fn count_instruction(content: String) -> usize {
    let mut instructions = 0usize;
    for line in content.split('\n') {
        // NOTE: Since ? can be everything we don't need the ending question marks
        let line = line.trim_end_matches('?');

        // NOTE: Case 1: Only question marks ("???????")
        if line.is_empty() {
            instructions += 1;
            continue;
        }

        let mut chars: HashMap<char, Vec<usize>> = HashMap::new();
        for (index, char) in line.char_indices() {
            chars
                .entry(char)
                .and_modify(|indexes| indexes.push(index))
                .or_insert(vec![index]);
        }

        // NOTE: Case 2: Only 1 char ("r?rr?" or "rrrr")
        if chars.len() == 1 || (chars.len() == 2 && chars.contains_key(&'?')){
            instructions += 1;
            continue;
        }

        // NOTE: Case 3: Full chars no repeating ("rby")
        if chars
            .iter()
            .filter(|&indexes| indexes.1.len() == 1 && indexes.0 != &'?')
            .count()
            == chars.len()
        {
            instructions += chars.len();
            continue;
        }

        // NOTE: Case 4: Repeated patterns
        // Kinda brute forcing by continuously comparing each character
        // in the segment to its position in the next segments
        for segment_len in 2..=line.len() {
            let mut matched = true;
            for start in 0..segment_len {
                let mut prev_segment_char: Option<u8> = None;
                let mut column = start;
                while column < line.len() {
                    let char = line.as_bytes()[column];
                    if char != b'?' {
                        match prev_segment_char {
                            // In the previous segment, this column has a question mark
                            // r?? | ?by
                            // .^. | ... -> ?
                            // ... | .^. -> b
                            None => prev_segment_char = Some(char),

                            // Or it's the same as this one
                            // rb? | ?by
                            // .^. | ... -> b
                            // ... | .^. -> b
                            Some(prev) if prev == char => {}

                            // Different character now
                            // ry? | ?by
                            // .^. | ... -> y
                            // ... | .^. -> b
                            Some(_) => {
                                matched = false;
                                break;
                            }
                        }
                    }
                    column += segment_len;
                }
                if !matched {
                    break;
                }
            }
            if matched {
                instructions += segment_len;
                break;
            }
        }
    }
    instructions
}
