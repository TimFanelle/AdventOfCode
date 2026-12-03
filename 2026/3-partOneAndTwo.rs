use std::fs::File;
use std::io::{BufReader, BufRead};
fn main() {
	let grid_list = read_input("input.txt");
	println!("Part 1 solution: {}", p1(&grid_list));
	println!("Part 2 solution: {}", p2(&grid_list));
}

#[derive(Debug, PartialEq)]
struct TREE {
    x: i32,
    y: i32,
}

fn read_input(file_name: &str) -> Vec<TREE> {
	//open the file in read-only mode
    let file = File::open(file_name).expect("unable to open file");

    //create buffered reader
    let reader = BufReader::new(file);
	
	let mut tree_list = Vec::new();

	let mut row = 0;
	for line in reader.lines() {
		let temp = line.expect("nothing here, dude");
		temp.chars().enumerate().for_each(|(col, val)| if val == '#' { tree_list.push(TREE {x: col as i32, y: row as i32})});
		row += 1;
	}
	tree_list
}

fn p1(grid_list: &Vec<TREE>) -> usize {
	let total = grid_list.iter().map(|t| determine_squares(grid_list, &t, false)).sum();
	total
}

fn p2(grid_list: &Vec<TREE>) -> usize {
	let total: usize = grid_list.iter().map(|t| determine_squares(grid_list, &t, true)).sum();
	total / 4
}

fn determine_squares(grid_list: &Vec<TREE>, corner: &TREE, allow_rotated: bool) -> usize {
    if !allow_rotated {
		let count = grid_list.iter().filter(|t| {
			let dx = t.x - corner.x;
	
			t.x > corner.x
			&& t.y == corner.y
				&& grid_list.contains(&TREE {
					x: corner.x,
					y: corner.y + dx
				})
				&& grid_list.contains(&TREE {
					x: t.x,
					y: t.y + dx
				})
		}).count();

		count
	} else {
		grid_list.iter()
			.filter(|t| **t != *corner)
			.map(|t| {
				grid_list.iter()
					.filter(|tt| {
						if **tt == *corner || **tt == *t {
							return false;
						}
	
						// Only consider each pair once.
						if (tt.x, tt.y) <= (t.x, t.y) {
							return false;
						}
	
						let dx1 = t.x as isize - corner.x as isize;
						let dy1 = t.y as isize - corner.y as isize;
	
						let dx2 = tt.x as isize - corner.x as isize;
						let dy2 = tt.y as isize - corner.y as isize;
	
						// Equal side lengths and perpendicular sides.
						dx1 * dx1 + dy1 * dy1 == dx2 * dx2 + dy2 * dy2
							&& dx1 * dx2 + dy1 * dy2 == 0
					})
					.filter(|tt| {
						let x4 = t.x as isize + tt.x as isize - corner.x as isize;
						let y4 = t.y as isize + tt.y as isize - corner.y as isize;
	
						x4 >= 0 && y4 >= 0
							&& grid_list.contains(&TREE {
								x: x4 as i32,
								y: y4 as i32,
							})
					})
					.count()
			})
			.sum()
	}
}