use std::env;
use std::{fs, println};

mod day1;
mod day2;
mod day3;
mod day4;

fn main() {

	println!("Happy Holidays");

    let args: Vec<String> = env::args().collect();

    let day_to_run = &args[1];
    let which_part = &args[2];

	let problem_input = get_input_data(day_to_run);

	let result = match (day_to_run.as_str(), which_part.as_str()) {
		("1", "1") => day1::product_most_common_ids(problem_input),
		("1", "2") => day1::product_least_common_ids(problem_input),
		("2", "1") => day2::farming_robot_distance(problem_input),
		("2", "2") => day2::max_farming_robot_distance(problem_input),
		("3", "1") => day3::how_many_squares_in_forest(problem_input),
		("3", "2") => day3::how_many_squares_in_nongrid_forest(problem_input),
		("4", "1") => day4::required_printer_instructions(problem_input),
		_ => None,
	};

	if let Some(ans) = result {
		println!("Answer to day {} part {} is {}", day_to_run, which_part, ans.to_string());
	}
	else {
		println!("Bad day");
	}
}


fn get_input_data(day_num: &String) -> String {
	let mut input_file_path = String::from("input_data/day");
	input_file_path.push_str(day_num);

	// Give option for test.txt for testing small dataset
	input_file_path.push_str("/input.txt");
	// input_file_path.push_str("/test.txt");

	fs::read_to_string(input_file_path).expect("Should have been able to read the file")
}