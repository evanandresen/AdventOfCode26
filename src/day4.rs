use std::println;


pub fn required_printer_instructions(input_data: String) -> Option<u64> {
	println!("Hello Day 4");

    let mut number_required_instructions: u64 = 0;

    for line in input_data.lines() {
        number_required_instructions += min_instructions_for_barcode(line) as u64;
    }




    Some(number_required_instructions)
}


fn min_instructions_for_barcode(barcode: &str) -> u16 {

    let mut min_instructions = (barcode.len() - 1) as u16;

    for num_instruction_i in 1..barcode.len() {

        if barcode_can_split_by(num_instruction_i, barcode) {
            min_instructions = num_instruction_i as u16;
            break;
        }
    }
    min_instructions
}

fn barcode_can_split_by(instruction_size: usize, barcode: &str) -> bool {

    let mut potential_instruction = "?".repeat(instruction_size);

    let n = barcode.chars().collect::<Vec<_>>().chunks(2).map(|chunk| chunk.iter().cloned().collect()).collect();

    println!("{:?}", n);
    false
}