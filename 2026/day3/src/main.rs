use std::fs;


fn squares(v: Vec<Vec<char>>, with_rot: bool) -> i32 {
	let m = v.len() as i32;
	let n = v[0].len() as i32;
	let mut ans = 0; 
	let mut rot = 0;


	for i in 0..(m-1) {
		for j in 0..n {
			if v[i as usize][j as usize] == '.' {
				continue;
			}
			for k in (j+1)..n {
				if v[i as usize][k as usize] == '#' {
					let dist = k - j;
					if i + dist < m && v[(i + dist) as usize][j as usize] == '#' && v[(i + dist) as usize][k as usize] == '#' {
						ans+=1;
					}
				}
			}

			rot += rotated_squares(v.clone(), i as i32, j as i32);
		}
	}


	if with_rot {
		ans += rot;
	}

	return ans;
}

fn rotated_squares(v: Vec<Vec<char>>, i: i32, j: i32) -> i32 {
	let m = v.len() as i32;
	let n = v[0].len() as i32;
	let mut ans = 0; 

	for k in (i + 1)..(m - 1) {
		for a in (j + 1)..n {
			if v[k as usize][a as usize] == '#' {
				let del_i = k - i;
				let del_j = a - j;
				let ci = i + del_j;
				let cj = j - del_i;

				let di = k + del_j;
				let dj = a - del_i;

				if ci < m && cj >=  0  && di < m && dj >= 0 && v[ci as usize][cj as usize] == '#' && v[di as usize][dj as usize] == '#' {
					ans += 1;
				}

			}
			
		}
	}


	return ans;
	
}

fn part1(v: Vec<Vec<char>>) {
	let ans = squares(v.clone(), false);
	println!("{}", ans);
}

fn part2(v: Vec<Vec<char>>) {
	let ans = squares(v.clone(), true);
	println!("{}", ans);
}

fn main() {
	let file_path = "input.txt";
	let mut contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
	contents = contents.trim().to_string();

	let parts = contents.split("\n");
	let mut vec: Vec<Vec<char>> = Vec::new();

	for part in parts {
		vec.push(part.trim().to_string().chars().collect());
	}

	part1(vec.clone());
	part2(vec.clone());
}
