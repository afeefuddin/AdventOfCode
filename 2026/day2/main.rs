use std::fs;
use std::collections::HashMap;

fn translate(c: &char) -> i32 {
	let mut map = HashMap::new();
	map.insert('r', 0);
	map.insert('o', 1);
	map.insert('y', 2);
	map.insert('g', 3);
	map.insert('b', 4);
	map.insert('v', 5);

	return map.get(c).copied().unwrap();
}

fn farthestPoint(c: i32, avail: &[i32]) -> char {
	let mut farthestIdx = c;
	let mut d = 0;
	let v = ['r','o', 'y', 'g', 'b', 'v'];
	for i in 0..v.len() {
		if avail[i] == 1 {
			let diff = dist(c, i as i32);
			if diff > d {
				farthestIdx = i as i32;
				d = diff;
			}
		}
	}

	return v[farthestIdx as usize];
}

fn dist(c1: i32, c2: i32) -> i32 {
	let mut diff = c2 - c1;
	if diff <= 0 {
		diff += 6;
	}

	return diff;
}

fn part1(parts: Vec<char>) {

	let mut ans = 0;
	let mut cur = 0;

	for part in parts {
		let posn = translate(&part);
		let mut diff = posn - cur;
		if diff <= 0 {
			diff += 6;
		}
		cur = posn;
		ans += diff;
	}

	println!("Part1: {}", ans);
}

fn part2(parts: Vec<char>) {
	let mut ans = 0;

	let mut avail: [i32; 6] = [0; 6];

	let mut map: HashMap<char, i32> = HashMap::new();

	for part in parts {
		let t = translate(&part);
		avail[t as usize] = 1;
		let count = map.entry(part).or_insert(0);
		*count += 1;
	}

	let mut cur = 'r';
	if avail[0] == 0 {
		cur = farthestPoint(translate(&cur), &avail);
	} else {
		ans += 6 
	}
	
	loop {
		ans += (map.get(&cur).copied().unwrap() - 1) * 6;

		let t =  translate(&cur) as usize;
		avail[t] = 0;
		let newF = farthestPoint(translate(&cur), &avail);

		if newF == cur {
			break;
		}
		let jump = dist(translate(&cur), translate(&newF));
		ans += jump;
		cur = newF;
	}

	println!("Part2 {}", ans);

}

fn main() {
	let file_path = "input.txt";
	let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
	let parts: Vec<char> = contents.trim().to_string().chars().collect();
	part1(parts.clone());
	part2(parts.clone());

}
