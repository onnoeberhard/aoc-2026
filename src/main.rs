mod day01;
mod day02;
mod day03;
mod day04;
mod day05;

fn main() {
    let input = &std::fs::read_to_string("dat/day01.txt").unwrap();
    println!("Day 01: {:?}", day01::sol(input));
    let input = &std::fs::read_to_string("dat/day02.txt").unwrap();
    println!("Day 02: {:?}", day02::sol(input));
    let input = &std::fs::read_to_string("dat/day03.txt").unwrap();
    println!("Day 03: {:?}", day03::sol(input));
    let input = &std::fs::read_to_string("dat/day04.txt").unwrap();
    println!("Day 04: {:?}", day04::sol(input));
    let input = &std::fs::read_to_string("dat/day05.txt").unwrap();
    println!("Day 05: {:?}", day05::sol(input));
}
