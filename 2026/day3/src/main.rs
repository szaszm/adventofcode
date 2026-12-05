use std::cmp::min;
use std::fs;
use std::fs::File;
use std::io::{BufReader, Read};

const TREE: char = '#';

fn num_squares_p1(grid: &[&[char]]) -> i32 {
	let mut squares = 0;
	for y in 0..grid.len() - 1 {
		for x in 0..grid[y].len() - 1 {
			let cur = grid[y][x];
			//print!("{}", grid[y][x]);
			if cur != TREE { continue; }
			let cols_left = grid[y].len() - x;
			let rows_left = grid.len() - y;
			let sq_left = min(cols_left, rows_left);
			for i in 1..sq_left {
				let right = grid[y][x+i];
				let down = grid[y+i][x];
				let across = grid[y+i][x+i];
				if right == TREE && down == TREE && across == TREE {
					println!("square ({},{}) size {}", x, y, i);
					squares += 1;
				}
			}
		}
		//println!();
	}
	squares
}

fn num_squares_p2(grid: &[&[char]]) -> i32 {
	let mut squares = 0;
	let in_bounds = |(x, y): (isize, isize)| {
		y >= 0 && y < grid.len() as isize && x >= 0 && x < grid[y as usize].len() as isize
	};
	let is_tree = |(x, y): (isize, isize)| {
		in_bounds((x, y)) && grid[y as usize][x as usize] == TREE
	};
	for y in 0..grid.len() as isize - 1 {
		for x in 0..grid[y as usize].len() as isize - 1 {
			let cur = grid[y as usize][x as usize];
			//print!("{}", grid[y][x]);
			if cur != TREE { continue; }
			// for each square that is right of this, if it's a tree, assuming it's the right one, calculate the difference
			// check the square by the diff rotated 90deg, and the sum of the two. If all are trees, square!
			// possible speedup: list of all tree coordinates, sorted by column, scan the right side in that
			for j in 0..=y as isize {
				for i in (x as isize+1)..grid[j as usize].len() as isize {
					if !is_tree((i, j)) { continue; }
					let diff = (i as isize - x as isize, j as isize - y as isize);
					let down_diff = (-diff.1, diff.0);
					let down_coords = (x + down_diff.0, y + down_diff.1);
					if !is_tree(down_coords) { continue; }
					let across_diff = (diff.0 + down_diff.0, diff.1 + down_diff.1);
					let across_coords = (x + across_diff.0, y + across_diff.1);
					if !is_tree(across_coords) { continue; }

					println!("square ({},{}) diff ({},{})", x, y, i, j);
					squares += 1;
				}
			}
		}
		//println!();
	}
	squares
}

fn num_squares_p1_str(grid: &str) -> i32 {
	let grid = grid.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
	let slices = grid.iter().map(|line| line.as_slice()).collect::<Vec<_>>();
	num_squares_p1(&slices)
}

fn num_squares_p2_str(grid: &str) -> i32 {
	let grid = grid.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
	let slices = grid.iter().map(|line| line.as_slice()).collect::<Vec<_>>();
	num_squares_p2(&slices)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let value = fs::read_to_string("input.txt")?;
	println!("squares: {}", num_squares_p2_str(value.as_str()));

	/*
	for test in TESTS_P1 {
		println!("squares: {}", num_squares_p1_str(test));
	}

	for test in TESTS_P2 {
		println!("squares: {}", num_squares_p2_str(test));
	}
	 */

	Ok(())
}


const TESTS_P1: &[&str] = &[
	// 1 square each
	"#...#
.....
.....
.....
#...#
",
	".#..#
.....
.....
.#..#
.....
",
	".....
.....
.##..
.##..
.....
",
	"#.###
.##.#
##.##
.#.#.
.##.#
",
	// 2 squares each
	"#..#
.##.
.##.
#..#
",
	"#...#
.....
..#.#
.....
#.#.#
",
	"#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
	".##..
.##.#
.....
#.##.
..##.
",
	// 5sq
	"#.#.#
.....
#.#.#
.....
#.#.#
",
	// 30sq
	"#####
#####
#####
#####
#####
"
];

const TESTS_P2: &[&str] = &[
	// 1
	"#...#
.....
.....
.....
#...#
",
	".#...
....#
.....
#....
...#.
",
	"..#..
.....
#...#
.....
..#..
",
	"....#..
.......
#......
.......
......#
.......
..#....
",
	// 6
	"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
	"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
	// 5
	"#.###
.##.#
##.##
.#.#.
.##.#
",
	// 196
	"#######
#######
#######
#######
#######
#######
#######
"
];