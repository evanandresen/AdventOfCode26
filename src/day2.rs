use std::println;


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

    let mut color_count: HashMap<char, u16> = HashMap::new();

    for char_n in input_data.chars() {
        
    }


    farming_robot_distance(input_data)
}
