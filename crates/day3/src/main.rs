use std::collections::HashSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = shared::read_file("crates/day3/test.txt".into());

    let forest: Vec<&str> = content.split('\n').collect();
    let mut positions: HashSet<(i128, i128)> = HashSet::new();

    for row in 0..forest.len() {
        for (col, spot) in forest[row].char_indices() {
            if spot == '#' {
                positions.insert((row as i128, col as i128));
            }
        }
    }

    let mut axis_squares = 0u64;
    let mut rotated_squares = 0u64;
    for &p1 in &positions {
        for &p2 in &positions {
            if p1 == p2 {
                continue;
            }

            let dx = p2.0 - p1.0;
            let dy = p2.1 - p1.1;

            let p3 = (p1.0 - dy, p1.1 + dx);
            if p3.0 < 0 || p3.1 < 0 || !positions.contains(&p3) {
                continue;
            }
            let p4 = (p2.0 - dy, p2.1 + dx);
            if p4.0 < 0 || p4.1 < 0 || !positions.contains(&p4) {
                continue;
            }

            // NOTE: p1 should have the smallest vertex
            if p1 != p1.min(p2).min(p3).min(p4) {
                continue;
            }

            if dx == 0 || dy == 0 {
                axis_squares += 1;
            } else {
                rotated_squares += 1;
            }
        }
    }

    println!("Axis aligned squares: {axis_squares}");
    println!("Rotated squares:      {rotated_squares}");
    println!("Total:                {}", axis_squares + rotated_squares);

    Ok(())
}
