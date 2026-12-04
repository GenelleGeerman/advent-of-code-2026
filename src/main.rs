use std::{collections::HashMap, fs, str::Chars};

fn main() {
    println!("--- Day 1 ---");
    let day_one_output = day_one(fs::read_to_string("./inputs/day_one").unwrap());
    println!("part 1 = {:?}", day_one_output.0);
    println!("part 2 = {:?}", day_one_output.1);
    println!("--- Day 2 ---");
    let day_two_output = day_two(fs::read_to_string("./inputs/day_two").unwrap());
    println!("part 1 = {:?}", day_two_output.0);
    println!("part 2 = {:?}", day_two_output.1);
}

fn day_one(input: String) -> (i32, i32) {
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

    return (output_part_one, output_part_two);
}

fn day_two(input: String) -> (i32, i32) {
    let mut color_map: HashMap<char, i32> = HashMap::new();
    color_map.insert('r', 1);
    color_map.insert('o', 2);
    color_map.insert('y', 3);
    color_map.insert('g', 4);
    color_map.insert('b', 5);
    color_map.insert('v', 6);

    fn loop_through(chars: Chars, color_map: &HashMap<char, i32>) -> i32 {
        let mut position = 'r';
        let mut output = 0;
        for waypoint in chars {
            let mut val = ((color_map[&waypoint] - color_map[&position]) + 6) % 6;
            if waypoint == position {
                val = 6;
            }
            position = waypoint;
            output += val;
        }
        return output;
    }
    let output_part_one = loop_through(input.lines().next().unwrap().chars(), &color_map);

    color_map.insert('r', 6);
    color_map.insert('o', 1);
    color_map.insert('y', 2);
    color_map.insert('g', 3);
    color_map.insert('b', 4);
    color_map.insert('v', 5);
    let mut input_two: Vec<char> = input.lines().next().unwrap().chars().collect();
    input_two.sort_by(|a, b| color_map[b].cmp(&color_map[a]));

    let output_part_two = loop_through(stringify!(input_two).chars(), &color_map);
    return (output_part_one, output_part_two);
}

fn day_three(input: String) -> (i32, i32) {
    let mut trees: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut coord = (0, 0);
    let mut y_level = 0;
    for row in input.lines() {
        let mut t = Vec::new();
        trees.insert(y_level, t);
        coord.0 = 0;
        coord.1 = y_level;
        for column in row.chars() {
            if column == '#' {
                t.push(coord);
            }
            coord.0 += 1;
        }
        coord.1 += 1;
    }
    trees.sort_by(|a, b| a.1.cmp(&b.1));
    let mut prev_tree: Option<(i32, i32)> = None;
    let mut part_1 = 0;
    for tree in &trees {
        println!("{}, {}", tree.0, tree.1);
        if prev_tree == None {
            prev_tree = Some(*tree);
            continue;
        }
        let left = prev_tree.unwrap();
        let right = tree;

        let b_right = (right.0, right.0 - left.0);
        let b_left = (left.0, right.0 - left.0);
        if trees.contains(&b_right) && trees.contains(&b_left) {
            part_1 += 1;
        }
    }
    return (part_1, 0);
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

    #[test]
    fn day_three_test_1() {
        let output = day_three("#...#\n.....\n.....\n.....\n#...#".to_string());

        assert_eq!(1, output.0);
    }
}
