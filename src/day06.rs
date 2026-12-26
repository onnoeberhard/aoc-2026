use std::collections::{HashMap, HashSet, VecDeque};

pub fn sol(input: &str) -> (u32, (u32, u32)) {
    let pos = HashMap::from(
        [(1, (47., 30.)), (2, (29., 59.)), (3, (56., 35.))]);

    // Build adjacency map
    let mut a: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.trim().lines() {
        let line: Vec<_> = line.split('-').collect();
        let i: u32 = line[0].parse().unwrap();
        let js: Vec<_> =
            line[1].split(',').map(str::parse).flatten().collect();
        for j in js {
            a.entry(i).or_default().insert(j);
            a.entry(j).or_default().insert(i);
        }
    }

    // Label coordinates of grid
    let mut b: HashMap<u32, (f64, f64)> = HashMap::new();
    let o = a.iter().filter(|(_, v)| v.len() == 2).next().unwrap().0;
    let mut q = VecDeque::from([*o]);
    let mut n = 0;
    while let Some(i) = q.pop_front() {
        let prev: Vec<_> = a[&i]
            .iter().filter(|j| b.contains_key(j)).map(|i| b[i]).collect();
        let mut x = prev.iter().map(|c| c.0).reduce(f64::max).unwrap_or(-1.);
        let mut y = prev.iter().map(|c| c.1).reduce(f64::max).unwrap_or(-1.);
        let z = y;
        if x <= 0. { y += 1. }
        if z <= 0. { x += 1. }
        if x == 1. && y == 1. && n < 2 {
            x = if n == 0 { 1. } else { 0. }; 
            y = if n == 0 { 0. } else { 1. }; 
            n += 1;
        }
        b.insert(i, (x, y));
        for j in a[&i].iter().filter(|j| !b.contains_key(j)) {
            if !q.contains(j) { q.push_back(*j) }
        }
    }

    // Adjust grid to align with `pos`
    let x = (b[&1].0, b[&1].1);
    let u = (b[&2].0 - x.0, b[&2].1 - x.1);
    let v = (b[&3].0 - x.0, b[&3].1 - x.1);
    for c in b.values_mut() {
        let y = (c.0 - x.0, c.1 - x.1);
        let a2 = (y.0 * u.1 - y.1 * u.0) / (v.0 * u.1 - v.1 * u.0);
        let a1 = (y.1 - a2 * v.1) / u.1;
        c.0 = pos[&1].0
            + a1 * (pos[&2].0 - pos[&1].0) + a2 * (pos[&3].0 - pos[&1].0);
        c.1 = pos[&1].1
            + a1 * (pos[&2].1 - pos[&1].1) + a2 * (pos[&3].1 - pos[&1].1);
    }

    // Find center node
    while a.len() > 1 {
        let b: HashMap<_, _> = a.iter().map(|(&k, v)| (k, v.len())).collect();
        for i in b.keys() {
            if b[&i] < 4 {
                let js = a.remove(&i).unwrap();
                for j in js { a.get_mut(&j).unwrap().remove(&i); }
            }
        }
    }
    (*a.keys().next().unwrap(), (b[&2026].0 as u32, b[&2026].1 as u32))
}

