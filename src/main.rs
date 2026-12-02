mod day01;
mod day02;

fn main() {
    let day1 = &std::fs::read_to_string("dat/day01.txt").unwrap();
    println!("Day 01: {:?}", day01::sol(day1));
    let day2 = &std::fs::read_to_string("dat/day02.txt").unwrap();
    println!("Day 02: {:?}", day02::sol(day2));
}
