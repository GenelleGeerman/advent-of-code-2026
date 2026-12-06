use std::collections::HashMap;

pub fn day_one(input: String) -> (i32, i32) {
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
