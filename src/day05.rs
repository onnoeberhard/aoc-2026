use std::collections::HashSet;

use regex::{Regex, RegexSet};

pub fn sol(input: &str) -> (u32, u32) {
    let buts: Vec<Box<dyn Fn(u32) -> u32>> =
        input.trim().split(' ').map(b2f).collect();
    let mut set = HashSet::new();
    for i in 0..buts.len() {
        let s1 = buts[i](0);
        for j in 0..buts.len() {
            let s2 = buts[j](s1);
            for k in 0..buts.len() {
                set.insert(buts[k](s2));
            }
        }
    }
    let a = set.iter().sum(); 
    let mut set = HashSet::new();
    dfs(0, &buts, &mut set);
    let b = set.iter().sum();
    (a, b)
}

fn dfs(n: u32, buts: &Vec<Box<dyn Fn(u32) -> u32>>, set: &mut HashSet<u32>) {
    for i in 0..buts.len() {
        let n = buts[i](n);
        if n < 10_000 && !set.contains(&n) {
            set.insert(n);
            dfs(n, buts, set);
        }
    }
}

fn b2f(but: &str) -> Box<dyn Fn(u32) -> u32> {
    let patterns = [r"^\[(\d+)\]$", r"^\[\*(\d+)\]$", r"^\[/(\d+)\]$",
        r"^\[(\d+)->(\d+)\]$", r"^\[oct\]$", r"^\[bksp\]$"];
    let set = RegexSet::new(&patterns).unwrap();
    let res: Vec<Regex> =
        patterns.iter().map(|p| Regex::new(p).unwrap()).collect();
    let idx = set.matches(but).iter().next().unwrap();
    let caps: Vec<u32> = res[idx].captures(but).unwrap().iter().skip(1)
        .flatten().map(|d| d.as_str().parse::<u32>().unwrap()).collect();
    match idx {
        0 => Box::new(move |n| n * 10 + caps[0]),
        1 => Box::new(move |n| n * caps[0]),
        2 => Box::new(move |n| n / caps[0]),
        3 => Box::new(move |n| n.to_string().replace(
                &caps[0].to_string(), &caps[1].to_string()).parse().unwrap()),
        4 => Box::new(|n| format!("{:o}", n).parse().unwrap()),
        5 => Box::new(|n| n / 10),
        _ => Box::new(|n| n)
    }
}

