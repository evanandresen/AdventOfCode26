use std::env;


mod day1;

fn main() {

    let args: Vec<String> = env::args().collect();

    let day_to_run = &args[1];

	println!("Happy Holidays");
	match day_to_run.as_str() {
		"1a" => day1::solve(),
		_ => println!("Bad day"),
	}
}
