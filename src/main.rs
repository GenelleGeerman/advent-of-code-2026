use std::{collections::HashMap, fs};

fn main() {
    let day_one_input = fs::read_to_string("./inputs/day_one").unwrap();
    let mut m: HashMap<i32,  i32> = HashMap::new();
    day_one_input.lines().for_each(|line| {
      let v =  line.parse::<i32>().unwrap();
      if m.contains_key(&v) {
        m.insert(v, m[&v]+1);
      }else {
       m.insert(v, 1);   
      }
});
let mut tup:Vec<(i32,i32)> = Vec::new();
for kvp in m{
tup.push((kvp.0,kvp.1));
}
tup.sort_by(|a,b| b.1.cmp(&a.1));
let output = tup[0].0 * tup[1].0 * tup[2].0;
    println!("{:?}", output);
}
