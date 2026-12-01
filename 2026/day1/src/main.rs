use std::fs::File;
use std::io::{BufRead, BufReader};
use itertools::Itertools;

fn main() {
    let value = BufReader::new(File::open("input.txt").expect("failed to open file"))
        .lines()
        .filter(|x| x.as_ref().map(|y| !y.is_empty()).unwrap_or(false))
        .map(|x| x.expect("filtered empty lines above").parse().expect("not a number?"))
        .sorted()  // chunk_by is a lazy grouping that needs a sorted list for this use case
        .chunk_by(|x: &i32| *x)
        .into_iter()
        .map(|(key, group)| (key, group.count()))
        //.k_largest_by_key(3, |(key, count)| *count)  // part 1
        .k_smallest_by_key(3, |(key, count)| *count)  // part 2
        .map(|(key, group)| key)
        .fold(1, |a, b| a * b)
        ;

    println!("{:?}", value);
}
