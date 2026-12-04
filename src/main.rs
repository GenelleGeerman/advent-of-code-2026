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

    println!("--- Day 3 ---");
    let day_three_output = day_three(fs::read_to_string("./inputs/day_three").unwrap());
    println!("part 1 = {:?}", day_three_output.0);
    println!("part 2 = {:?}", day_three_output.1);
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

    let output_part_two = loop_through(
        input_two.iter().cloned().collect::<String>().chars(),
        &color_map,
    );
    return (output_part_one, output_part_two);
}

fn day_three(input: String) -> (i32, i32) {
    let mut part_1 = 0;
    let mut trees = Vec::new();

    let mut coord: (i32, i32) = (0, 0);
    for line in input.lines() {
        coord.0 = 0;

        for pos in line.chars() {
            if pos == '#' {
                trees.push(coord);
            }
            coord.0 += 1;
        }
        coord.1 += 1;
    }

    let rows = input.lines().count() as i32;
    for i in 0..rows {
        let row: Vec<(i32, i32)> = trees.iter().filter(|a| a.1.eq(&i)).copied().collect();
        for tree in &row {
            // println!("tree: {}, {}", tree.0, tree.1);
            for next_tree in &row {
                if next_tree.0 <= tree.0 {
                    continue;
                }
                let distance = (next_tree.0 - tree.0) + tree.1;
                if trees.contains(&(tree.0, distance)) && trees.contains(&(next_tree.0, distance)) {
                    // println!("square found!");
                    // println!(
                    //     "({}, {})    ({}, {})",
                    //     tree.0, tree.1, next_tree.0, next_tree.1
                    // );
                    // println!(
                    //     "({}, {})    ({}, {})",
                    //     tree.0, distance, next_tree.0, distance
                    // );
                    part_1 += 1;
                }
            }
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
        let output = day_three(
            "#...#
.....
.....
.....
#...#
"
            .to_string(),
        );
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_2() {
        let output = day_three(
            ".#..#
.....
.....
.#..#
.....
"
            .to_string(),
        );
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_3() {
        let output = day_three(
            ".....
.....
.##..
.##..
....."
                .to_string(),
        );
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_4() {
        let output = day_three(
            "#.###
.##.#
##.##
.#.#.
.##.#
"
            .to_string(),
        );
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_5() {
        let output = day_three(
            "#..#
.##.
.##.
#..#
"
            .to_string(),
        );
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_6() {
        let output = day_three(
            "#...#
.....
..#.#
.....
#.#.#
"
            .to_string(),
        );
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_7() {
        let output = day_three(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
            .to_string(),
        );
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_8() {
        let output = day_three(
            ".##..
.##.#
.....
#.##.
..##.
"
            .to_string(),
        );
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_9() {
        let output = day_three(
            "#.#.#
.....
#.#.#
.....
#.#.#
"
            .to_string(),
        );
        assert_eq!(5, output.0);
    }

    #[test]
    fn day_three_test_10() {
        let output = day_three(
            "#####
#####
#####
#####
#####
"
            .to_string(),
        );
        assert_eq!(30, output.0);
    }
}
