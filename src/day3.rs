pub fn day_three(input: String) -> (i32, i32) {
    let mut part_1 = 0;
    let mut part_2 = 0;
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
            for next_tree in &row {
                if next_tree.0 <= tree.0 {
                    continue;
                }
                let distance = (next_tree.0 - tree.0) + tree.1;
                if trees.contains(&(tree.0, distance)) && trees.contains(&(next_tree.0, distance)) {
                    part_1 += 1;
                    part_2 += 1;
                }
            }

            for diag_one in trees.clone() {
                let diff = (diag_one.0 - tree.0, diag_one.1 - tree.1);
                let diag_two = (tree.0 - diff.1, tree.1 + diff.0);
                if diag_one.1 <= tree.1 || diag_one.0 == tree.0 {
                    continue;
                }
                let diff2 = (tree.0 - diag_two.0, tree.1 - diag_two.1);
                let diag_three = (diag_two.0 - diff2.1, diag_two.1 + diff2.0);
                if diag_two.1 <= tree.1
                    || diag_three.1 <= tree.1
                    || !trees.contains(&diag_two)
                    || !trees.contains(&diag_three)
                {
                    continue;
                }

                part_2 += 1;
            }
        }
    }
    return (part_1, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn day_three_test_1() {
        let output = day_three("#...#\n.....\n.....\n.....\n#...#".to_string());
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_2() {
        let output = day_three(".#..#\n.....\n.....\n.#..#\n.....".to_string());
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_3() {
        let output = day_three(".....\n.....\n.##..\n.##..\n.....".to_string());
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_4() {
        let output = day_three("#.###\n.##.#\n##.##\n.#.#.\n.##.#".to_string());
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_three_test_5() {
        let output = day_three("#..#\n.##.\n.##.\n#..#".to_string());
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_6() {
        let output = day_three("#...#\n.....\n..#.#\n.....\n#.#.#".to_string());
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_7() {
        let output =
            day_three("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#".to_string());
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_8() {
        let output = day_three(".##..\n.##.#\n.....\n#.##.\n..##.".to_string());
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_three_test_9() {
        let output = day_three("#.#.#\n.....\n#.#.#\n.....\n#.#.#".to_string());
        assert_eq!(5, output.0);
    }

    #[test]
    fn day_three_test_10() {
        let output = day_three("#####\n#####\n#####\n#####\n#####".to_string());
        assert_eq!(30, output.0);
    }

    #[test]
    fn day_three_test_11() {
        let output = day_three(
            "#...#
.....
.....
.....
#...#"
                .to_string(),
        );
        assert_eq!(1, output.1);
    }

    #[test]
    fn day_three_test_12() {
        let output = day_three(
            ".#...
....#
.....
#....
...#.
"
            .to_string(),
        );
        assert_eq!(1, output.1);
    }

    #[test]
    fn day_three_test_13() {
        let output = day_three(
            "..#..
.....
#...#
.....
..#.."
                .to_string(),
        );
        assert_eq!(1, output.1);
    }

    #[test]
    fn day_three_test_14() {
        let output = day_three(
            "....#..
.......
#......
.......
......#
.......
..#....
"
            .to_string(),
        );
        assert_eq!(1, output.1);
    }

    #[test]
    fn day_three_test_15() {
        let output = day_three(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            .to_string(),
        );
        assert_eq!(6, output.1);
    }

    #[test]
    fn day_three_test_16() {
        let output = day_three(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            .to_string(),
        );
        assert_eq!(6, output.1);
    }

    #[test]
    fn day_three_test_17() {
        let output = day_three(
            "#.###
.##.#
##.##
.#.#.
.##.#
"
            .to_string(),
        );
        assert_eq!(5, output.1);
    }

    #[test]
    fn day_three_test_18() {
        let output = day_three(
            "#######
#######
#######
#######
#######
#######
#######
"
            .to_string(),
        );
        assert_eq!(196, output.1);
    }
}
