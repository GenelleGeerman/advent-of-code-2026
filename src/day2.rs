use std::{collections::HashMap, str::Chars};

pub fn day_two(input: String) -> (i32, i32) {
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
