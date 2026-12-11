use std::fs;
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

fn main() {
    println!("--- Day 1 ---");
    let day_one_output = day1::day_one(fs::read_to_string("./inputs/day_one").unwrap());
    println!("part 1 = {:?}", day_one_output.0);
    println!("part 2 = {:?}", day_one_output.1);

    println!("--- Day 2 ---");
    let day_two_output = day2::day_two(fs::read_to_string("./inputs/day_two").unwrap());
    println!("part 1 = {:?}", day_two_output.0);
    println!("part 2 = {:?}", day_two_output.1);

    println!("--- Day 3 ---");
    let day_three_output = day3::day_three(fs::read_to_string("./inputs/day_three").unwrap());
    println!("part 1 = {:?}", day_three_output.0);
    println!("part 2 = {:?}", day_three_output.1);

    println!("--- Day 4 ---");
    let day_two_output = day4::day_four(fs::read_to_string("./inputs/day_four").unwrap());
    println!("part 1 = {:?}", day_two_output.0);
    println!("part 2 = {:?}", day_two_output.1);

    println!("--- Day 5 ---");
    let day_five_output = day5::day_five(fs::read_to_string("./inputs/day_five").unwrap());
    println!("part 1 = {:?}", day_five_output.0);
    println!("part 2 = {:?}", day_five_output.1);
}
