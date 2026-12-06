pub fn sol(input: &str) -> (u32, u32) {
    let mut a = 0;
    for line in input.trim().lines().map(str::as_bytes) {
        a += (1..line.len()).find(|l| test(line, *l)).unwrap_or(line.len());
    }
    let code: Vec<u8> = 
        input.as_bytes().iter().copied().filter(|c| *c != b'\n').collect();
    let b = (1..code.len()).find(|l| test(&code, *l)).unwrap_or(code.len());
    (a as u32, b as u32)
}

fn test(line: &[u8], l: usize) -> bool {
    let mut mask = vec![b'?'; l];
    for i in 0..line.len().div_ceil(l) {
        for j in 0..l {
            if i * l + j >= line.len() { return true }
            if line[i * l + j] == mask[j]
                || line[i * l + j] == b'?' { continue }
            if mask[j] == b'?' {
                mask[j] = line[i * l + j];
                continue
            }
            return false
        }
    }
    true
}
