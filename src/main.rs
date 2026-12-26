mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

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
    let input = &std::fs::read_to_string("dat/day06.txt").unwrap();
//     let input = "7-8
// 6-9,8
// 1-4,6
// 5-7,6,2
// 9-2,4
// 3-1
// 8-3";
    println!("Day 06: {:?}", day06::sol(input));
}
