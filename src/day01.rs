use std::collections::HashMap;
use std::io;

pub fn sol() -> (i32, i32){
    let mut nums = HashMap::new();
    for line in io::stdin().lines() {
        let Ok(num) = line.unwrap().parse::<i32>() else { break };
        *nums.entry(num).or_insert(0) += 1;
    }
    let mut keys: Vec<&i32> = nums.keys().collect();
    keys.sort_by_key(|k| -nums[k]);
    let a = keys[..3].iter().copied().product();
    let b = keys[keys.len() - 3..].iter().copied().product();
    (a, b)
}
