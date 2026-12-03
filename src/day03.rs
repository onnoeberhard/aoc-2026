pub fn sol(input: &str) -> (u32, u32) {
    let mut a = 0;
    let lines: Vec<&[u8]> = input.trim().lines().map(str::as_bytes).collect();
    for (i, line) in lines.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c == b'.' { continue }
            for k in (j + 1)..line.len().min(j + lines.len() - i) {
                if line[k] == b'#' && lines[i + k - j][j] == b'#' 
                    && lines[i + k - j][k] == b'#' { a += 1 }
            }
        }
    }
    let mut b = 0;
    for i in 0..lines.len() {
        for j in 0..lines[i].len() {
            for k in (j + 1)..lines[i].len().min(j + lines.len() - i) {
                for l in 0..(k - j) {
                    if lines[i][j + l] == b'#' && lines[i + l][k] == b'#'
                        && lines[i + k - j][k - l] == b'#'
                        && lines[i + k - j - l][j] == b'#' { b += 1 }
                }
            }
        }
    }
    (a, b)
}
