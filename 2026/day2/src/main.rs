use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::iter;
use itertools::Itertools;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn color_to_index(color: char) -> u8 {
	COLORS.iter().position(|c| *c == color).expect("unknown color") as u8
}

fn next_of(current_pos: usize, color_index: u8) -> usize {
	let current_color_index = current_pos % COLORS.len();
	if current_color_index < color_index as usize {
		current_pos + color_index as usize - current_color_index
	} else {
		current_pos - current_color_index + COLORS.len() + color_index as usize
	}
}

fn execute(program: &str) -> usize {
	program
			.chars()
			.into_iter()
			.map(color_to_index)
			.fold(0, next_of)
}

fn rearrange(program: &str) -> String {
	let groups = program
			.chars()
			.into_iter()
			.map(color_to_index)
			.sorted()
			.chunk_by(|x| *x)
			.into_iter()
			.map(|(key, group)| {(key, group.count())})
			.collect::<HashMap<u8, usize>>();
	let rotated_colors = {
		let mut result = COLORS;
		result.rotate_right(COLORS.len() - 1);
		result.reverse();
		result
	};
	rotated_colors.map(|color| {
		iter::repeat_n(color, *groups.get(&color_to_index(color)).unwrap_or(&0usize))
				.collect::<String>()
	})
			.join("")

}

fn part2(program: &str) -> (String, usize) {
	let rearranged = rearrange(program);
	let end_state = execute(&rearranged);
	(rearranged, end_state)
}

fn main() {
	let contents = BufReader::new(File::open("input.txt").expect("failed to open file"))
			.lines()
			.filter(|x| x.as_ref().map(|y| !y.is_empty()).unwrap_or(false))
			.map(|x| x.expect("filtered empty lines above")
					.trim()
					.to_owned())
			.collect::<Vec<_>>();
	for program in contents {
		println!("========================================");
		println!("program: {program}");
		println!("part1 end: {}", execute(&program));
		let (rearranged, p2end) = part2(&program);
		println!("part2 rearranged: {rearranged}");
		println!("part2 end: {p2end}");
		println!("========================================");
	}
}
