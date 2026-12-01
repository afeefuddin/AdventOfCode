use std::env;
use std::fs;
use std::collections::HashMap;


fn main() {
	let file_path = "input.txt";
	let mut contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

	contents = contents.trim().to_string();

	let parts = contents.split("\n");


	let mut freq: HashMap<i64, i64> = HashMap::new();

	for part in parts {
		let numb: i64 = part.parse().expect("Not a number!");

		let count = freq.entry(numb).or_insert(0);
		*count += 1;
	}


	let mut vals: Vec<(&i64, &i64)> = freq.iter().collect();
	vals.sort_by(|a, b| b.1.cmp(&a.1));

	println!("Most common");
	println!("{}", vals[0].0 * vals[1].0 * vals[2].0);


	println!("Least common");
	vals.sort_by(|a, b| a.1.cmp(&b.1));
	println!("{}", vals[0].0 * vals[1].0 * vals[2].0);
}
