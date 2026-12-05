use std::{fs, println};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};


pub fn solve() {
	println!("Hello Day 1");

	let contents = fs::read_to_string("input_data/day1/input.txt")
        .expect("Should have been able to read the file");

    let mut count_map: HashMap<u32, u16> = HashMap::new();  //count_map[id] = count

    for line in contents.lines() {
        let id: u32 = line.parse().unwrap();

        // Insert to count_map
        *count_map.entry(id).or_insert(1) += 1;

    }
    println!("{:?}", count_map);

    let mut rolling_top_3 = BinaryHeap::new();

    for (id, count) in count_map.iter() {
        rolling_top_3.push(Reverse((count, id)));

        if rolling_top_3.len() > 3 {
            rolling_top_3.pop();
        }
    }

    // Return top 3
    let n: u32 = rolling_top_3.drain().map(|Reverse((_count, id))| id).inspect(|id| println!("{}", id)).product();

    println!("{}", n);
    // n

}
