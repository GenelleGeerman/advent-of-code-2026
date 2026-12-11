use std::collections::HashSet;

pub fn day_four(input: String) -> (i32, i32) {
    fn read_loop(input: String) -> i32 {
        let mut output: i32 = 0;

        for line in input.lines() {
            let char_count = line
                .chars()
                .filter(|q| q.ne(&'?'))
                .collect::<HashSet<char>>()
                .len();
            if char_count <= 1 {
                output += 1;
                continue;
            }
            let line_char: Vec<char> = line.chars().collect();
            let mut cmd: Vec<char> = Vec::new();
            'outer: for pos in char_count..line_char.len() + 1 {
                cmd.clear();
                for i in 0..pos {
                    let mut x = *line_char.get(i).unwrap_or(&'?');
                    for j in 0..line.len() {
                        let y = *line_char.get(j).unwrap_or(&'?');
                        let z = *line_char.get(pos).unwrap_or(&'?');

                        if j % pos != i {
                            continue;
                        }

                        if x == '?' && y != '?' {
                            x = y;
                            continue;
                        }

                        if x != '?' && y == '?' {
                            continue;
                        }

                        if x != y {
                            continue 'outer;
                        }
                    }
                }
                if pos == 0 {
                    output += 1;
                }
                output += pos as i32;
                break;
            }
        }
        return output;
    }

    let mut part2: String = String::new();
    input.lines().for_each(|l| part2.push_str(l));
    return (read_loop(input), read_loop(part2));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn day_four_test_1() {
        let output = day_four("?????".to_string());
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_four_test_2() {
        let output = day_four("rrrrrrrr".to_string());
        assert_eq!(1, output.0);
    }
    #[test]
    fn day_four_test_3() {
        let output = day_four("rgbrgbrgb".to_string());
        assert_eq!(3, output.0);
    }
    #[test]
    fn day_four_test_4() {
        let output = day_four("o??v???y".to_string());
        assert_eq!(5, output.0);
    }

    #[test]
    fn day_four_test_5() {
        let output = day_four("rgbrgbrgbr".to_string());
        assert_eq!(3, output.0);
    }

    #[test]
    fn day_four_test_6() {
        let output = day_four("??bg?v??".to_string());
        assert_eq!(4, output.0);
    }

    #[test]
    fn day_four_test_7() {
        let output = day_four("?rv".to_string());
        assert_eq!(2, output.0);
    }

    #[test]
    fn day_four_test_8() {
        let output = day_four("??v".to_string());
        assert_eq!(1, output.0);
    }

    #[test]
    fn day_four_test_9() {
        let output = day_four(
            "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
            .to_string(),
        );
        assert_eq!(16, output.0);
    }

    #[test]
    fn day_four_test_10() {
        let output = day_four("v?g".to_string());
        assert_eq!(3, output.0);
    }

    #[test]
    fn day_four_test_11() {
        let output = day_four("b???y?".to_string());
        assert_eq!(3, output.0);
    }

    #[test]
    fn day_four_test_12() {
        let output = day_four("??v?g".to_string());
        assert_eq!(3, output.0);
    }

    #[test]
    fn day_four_test_13() {
        let output = day_four(
            "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
            .to_string(),
        );
        assert_eq!(29, output.1);
    }
}
