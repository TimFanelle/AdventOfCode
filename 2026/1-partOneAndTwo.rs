use std::fs::File;
use std::io::{BufReader, BufRead};
use std::collections::HashMap;
fn main() {
	println!("Part 1 solution: {}", p1());
	println!("Part 2 solution: {}", p2());
}

fn p1() -> u64 {
	let values = load_values_to_hashtable("1-input.txt");
	let mut hash_vec: Vec<(&u64, &usize)> = values.iter().collect();
    hash_vec.sort_by(|a, b| b.1.cmp(a.1));

	let end_val = hash_vec[0].0*hash_vec[1].0*hash_vec[2].0;
	
	end_val
}

fn p2() -> u64 {
	let values = load_values_to_hashtable("1-input.txt");
	let mut hash_vec: Vec<(&u64, &usize)> = values.iter().collect();
    hash_vec.sort_by(|a, b| b.1.cmp(a.1));

	let end_val = hash_vec.iter().rev().take(3).map(|(id, _)| *id).product();
	
	end_val
}

fn load_values_to_hashtable(file_name: &str) -> HashMap<u64,usize> {
	//open the file in read-only mode
    let file = File::open(file_name).expect("unable to open file");

    //create buffered reader
    let reader = BufReader::new(file);

	let mut values = HashMap::new();

	for line in reader.lines(){
		values.entry(line.expect("unable to read line").parse::<u64>().expect("not able to parse value")).and_modify(|v| *v += 1).or_insert(1);
    }

	return values;
}
