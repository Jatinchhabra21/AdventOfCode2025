use std::str::FromStr;
use crate::solutions::Solution;

pub struct Day1Part2;

impl Solution for Day1Part2 {
    fn solve(&self, input : String) -> String
    {
        let lines = input.lines();

        let initial_position: i32 = 50;

        let mut counter: i32 = 0;
        let mut current_position: i32 = initial_position;

        println!("The dial starts by pointing at {}", initial_position);

        for line in lines
        {
            let mut direction: i32 = 1;

            if line.starts_with('L') {
                direction = -1;
            }

            let rotate_by_str = line.get(1..).unwrap();

            let rotate_by = i32::from_str(rotate_by_str).unwrap();

            current_position += direction * rotate_by;

            current_position = current_position % 100;

            if (current_position == 0)
            {
                counter += 1;
            }

            if (current_position < 0) {
                current_position += 100;
            }


            println!("The dial is rotated {} to point at {}", line, current_position);
        }

        return counter.to_string();
    }
}