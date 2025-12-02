mod solutions;

use std::{env, fs};
use std::collections::HashMap;
use crate::solutions:: {day_1_part_1};
use crate::solutions::Solution;

fn main() {
    let args: Vec<String> = env::args().collect();

    let problem = &args[1];

    let filepath = &args[2];

    let input = fs::read_to_string(filepath).unwrap();


    let mut registry: HashMap<String, Box<dyn Solution>> = HashMap::new();

    registry.insert("Day1Part1".to_string(), Box::new(day_1_part_1::Day1Part1));

    if let Some(problem) = registry.get(problem.as_str()) {
        let result = problem.solve(input);
        println!("Result = {}", result);
    }
}
