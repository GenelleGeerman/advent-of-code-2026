pub fn day_five(input: String) -> (i32, i32) {
    return (0, 0);
}

#[cfg(test)]
mod day_5_tests {
    use crate::day5;

    #[test]
    fn test_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();
        let output = day5::day_five(input);
        assert_eq!(4268, output.0);
    }
}
