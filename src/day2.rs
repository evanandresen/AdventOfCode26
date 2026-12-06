use std::println;
use std::collections::HashMap;
use std::iter::repeat_n;


fn color_lut(color: char) -> Option<u16> {
    match color {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}


pub fn farming_robot_distance(input_data: String) -> Option<u64> {
	println!("Hello Day 2");

    let mut step_count: u32 = 0;
    let mut step_size: u16;
    let mut current_color_pos: u16 = 0; // Start on r which is 0 according to LUT

    for char_n in input_data.chars() {

        let Some(next_color) = color_lut(char_n) else { continue; };

        step_size = ((next_color + 5 - current_color_pos) % 6) + 1;

        step_count += step_size as u32;

        current_color_pos = color_lut(char_n).unwrap();
    }

    Some(step_count as u64)

}

pub fn max_farming_robot_distance(input_data: String) -> Option<u64> {

    let mut color_count: HashMap<char, u16> = HashMap::from([
            ('r', 0),
            ('o', 0),
            ('y', 0),
            ('g', 0),
            ('b', 0),
            ('v', 0),
        ]);
    
    for char_n in input_data.chars() {
        color_count.entry(char_n).and_modify(|counter| *counter += 1);
    }

    let mut best_robot_program = String::new();

    best_robot_program.extend(repeat_n('r', *color_count.get(&'r').unwrap() as usize));
    best_robot_program.extend(repeat_n('v', *color_count.get(&'v').unwrap() as usize));
    best_robot_program.extend(repeat_n('b', *color_count.get(&'b').unwrap() as usize));
    best_robot_program.extend(repeat_n('g', *color_count.get(&'g').unwrap() as usize));
    best_robot_program.extend(repeat_n('y', *color_count.get(&'y').unwrap() as usize));
    best_robot_program.extend(repeat_n('o', *color_count.get(&'o').unwrap() as usize));

    farming_robot_distance(best_robot_program)
}
