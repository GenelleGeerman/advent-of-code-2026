use std::collections::HashSet;

pub fn day_four(input: String) -> (i32, i32) {
    let mut part1: i32 = 0;
    for line in input.lines() {
        let char_count = line
            .chars()
            .filter(|q| q.ne(&'?'))
            .collect::<HashSet<char>>()
            .len();
        if char_count <= 1 {
            part1 += 1;
            continue;
        }
        let line_char: Vec<char> = line.chars().collect();
        let mut cmd: Vec<char> = Vec::new();
        'outer: for pos in char_count..line_char.len() + 1 {
            cmd.clear();
            for i in 0..line.len() {
                let x = *line_char.get(i).unwrap_or(&'?');
                let y = *line_char.get(pos + i).unwrap_or(&'?');
                if x == '?' && y == '?' {
                    continue;
                } else if x != '?' {
                    if cmd.get(i % pos).is_some_and(|c| c.eq(&'?')) {
                        cmd.insert(i % pos, x);
                    }
                    if cmd.get(i % pos).is_some_and(|c| c.ne(&x)) {
                        continue 'outer;
                    }
                }

                if x != y {
                    continue 'outer;
                }
            }
            if pos == 0 {
                part1 += 1;
            }
            part1 += pos as i32;
            break;
        }
    }

    return (part1, 0);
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
}
