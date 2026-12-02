use std::collections::HashMap;

pub fn sol(input: &str) -> (u32, u32) {
    let mut cols = HashMap::new();
    let mut a = 0;
    let mut x = 0;
    for y in input.chars().map(conv).flatten() {
        *cols.entry(y).or_insert(0) += 1;
        a += if y <= x { 6 } else { 0 } + y - x;
        x = y;
    }
    let mut b = cols[&0] * 6;
    let mut x = 0;
    for y in (1..6).rev().filter(|y| cols.contains_key(y)) {
        b += if y < x { 6 } else { 0 } + y - x;
        b += (cols[&y] - 1) * 6;
        x = y
    }
    (a, b)
}

fn conv(c: char) -> Result<u32, String> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err("invalid color".to_string()),
    }
}
