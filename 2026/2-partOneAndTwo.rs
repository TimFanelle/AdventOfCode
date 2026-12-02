use std::fs::File;
use std::io::{BufReader, BufRead};
use std::collections::HashMap;
fn main() {
	println!("Part 1 solution: {}", p1());
	println!("Part 2 solution: {}", p2());
}

fn p1() -> usize{
	let order = "roygbv";
	let prog_val = read_input();
	let order_distances = generate_distances(order);

	let dist : usize = prog_val
		.chars()
		.scan('r', 
			|prev, next| {
				let distance = order_distances[prev][&next];
				*prev = next;
				Some(distance)
			}
		)
		.sum();
	
	dist
}

fn p2() -> usize{
	let order = "roygbv";
	let prog_val = read_input();
	let order_distances = generate_distances(order);
	let new_prog = reorder_prog(&prog_val, "roygbv", &order_distances);

	let dist : usize = new_prog
		.chars()
		.scan('r', 
			|prev, next| {
				let distance = order_distances[prev][&next];
				*prev = next;
				Some(distance)
			}
		)
		.sum();
	
	dist
}

fn generate_distances(order: &str) -> HashMap<char, HashMap<char, usize>> {
	let mut final_hash = HashMap::new();
	for (idx, letter) in order.char_indices() {
		let mut lower_hash = HashMap::new();
		for (idxx, lett) in order.char_indices() {
			let distance = if idxx > idx {
				idxx - idx
			} else {
				idxx + order.len() - idx
			};
			lower_hash.insert(lett, distance);
		}
		final_hash.insert(letter, lower_hash);
	}

	final_hash
}

fn read_input() -> String {
	let file_name = "input.txt";
	//open the file in read-only mode
    let file = File::open(file_name).expect("unable to open file");

    //create buffered reader
    let reader = BufReader::new(file);

	return reader.lines().next().expect("failure").expect("failure");
}

fn reorder_prog(input: &str, ordering: &str, distances: &HashMap<char, HashMap<char, usize>>) -> String {
	let mut new_prog = String::new();
	let mut counts = HashMap::new();
	for letter in ordering.chars() {
		let c = input.chars().filter(|&c| c == letter).count();
		counts.insert(letter, c);
		//println!("{}", c);
	}
	new_prog += &"r".repeat(counts[&'r']);
	let mut remaining: String = ordering.chars().filter(|&c| c != 'r').collect();
	let mut last_letter = 'r';
	while !remaining.is_empty() {
		let option_distances = distances[&last_letter].clone();
		let highest = option_distances.iter().filter(|(key, _)| remaining.contains(**key)).max_by_key(|(_,val)| *val).map(|(key, _)| *key);
		let highest = match highest {
            Some(c) => c,
            None => break,
        };
		new_prog += &highest.to_string().repeat(counts[&highest]);
		remaining.retain(|c| c != highest);
		last_letter = highest;
	}

	return new_prog.to_string();
}