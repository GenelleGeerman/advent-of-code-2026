use std::{collections::HashMap, fs};

fn main() {
    println!("--- Day 1 ---");
    day_one(fs::read_to_string("./inputs/day_one").unwrap());
    println!("--- Day 2 ---");
    let day_two_output = day_two(fs::read_to_string("./inputs/day_two").unwrap());
    println!("part 1 = {:?}", day_two_output.0);
    println!("part 2 = {:?}", day_two_output.1);
}

fn day_one(input: String) {
    let mut m: HashMap<i32, i32> = HashMap::new();
    input.lines().for_each(|line| {
        let v = line.parse::<i32>().unwrap();
        if m.contains_key(&v) {
            m.insert(v, m[&v] + 1);
        } else {
            m.insert(v, 1);
        }
    });
    let mut tup: Vec<(i32, i32)> = Vec::new();
    for kvp in m {
        tup.push((kvp.0, kvp.1));
    }
    tup.sort_by(|a, b| b.1.cmp(&a.1));
    let output_part_one = tup[0].0 * tup[1].0 * tup[2].0;
    let output_part_two = tup[tup.len() - 1].0 * tup[tup.len() - 2].0 * tup[tup.len() - 3].0;
    println!("part 1 = {:?}", output_part_one);
    println!("part 2 = {:?}", output_part_two);
}

fn day_two(input: String) -> (i32, i32) {
    let mut color_map: HashMap<char, i32> = HashMap::new();
    color_map.insert('r', 1);
    color_map.insert('o', 2);
    color_map.insert('y', 3);
    color_map.insert('g', 4);
    color_map.insert('b', 5);
    color_map.insert('v', 6);

    let mut input_two: Vec<char> = Vec::new();

    let mut position = 'r';

    let mut output_part_one = 0;
    println!("  --  Part 1  --  ");
    for waypoint in input.lines().next().unwrap().chars() {
        let mut val = ((color_map[&waypoint] - color_map[&position]) + 6) % 6;
        if waypoint == position {
            val = 6;
        }
        println!(
            "pos: {}, {}| waypoint: {}, {}| val: {}",
            position, color_map[&position], waypoint, color_map[&waypoint], val
        );
        position = waypoint;
        output_part_one += val;

        input_two.push(waypoint);
    }

    println!("  --  Part 2  --  ");
    let mut output_part_two: i32 = 0;

    color_map.insert('r', 6);
    color_map.insert('o', 1);
    color_map.insert('y', 2);
    color_map.insert('g', 3);
    color_map.insert('b', 4);
    color_map.insert('v', 5);
    input_two.sort_by(|a, b| color_map[b].cmp(&color_map[a]));
    position = 'r';
    for waypoint in input_two {
        let mut val = ((color_map[&waypoint] - color_map[&position]) + 6) % 6;
        if waypoint == position {
            val = 6;
        }
        position = waypoint;
        output_part_two += val;
    }
    println!();
    return (output_part_one, output_part_two);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_two_test_1() {
        let output = day_two("roygbv".to_string());
        assert_eq!(11, output.0);
    }

    #[test]
    fn day_two_test_2() {
        let output = day_two("obbvb".to_string());
        assert_eq!(16, output.0);
    }

    #[test]
    fn day_two_test_3() {
        let output = day_two("vbgyor".to_string());
        assert_eq!(30, output.0);
    }

    #[test]
    fn day_two_test_4() {
        let output = day_two("rybryb".to_string());
        assert_eq!(32, output.1);
    }

    #[test]
    fn day_two_test_5() {
        let output = day_two("vrvbvg".to_string());
        assert_eq!(33, output.1);
    }

    #[test]
    fn day_two_test_6() {
        let output = day_two("groovyyoyo".to_string());
        assert_eq!(55, output.1);
    }

    #[test]
    fn day_two_test_7() {
        let output = day_two("roygbvroygbvroygbv".to_string());
        assert_eq!(103, output.1);
    }
}
