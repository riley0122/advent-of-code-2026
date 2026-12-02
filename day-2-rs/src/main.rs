use std::{fs, println};

pub const VALID_CHARS: [char;6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut traveled_distance: u32 = 0;
    let mut current_char = 'r';

    let characters =  input_file_content.chars();

    for c in characters {
        if !VALID_CHARS.iter().any(|e| c == *e) {continue;};
        traveled_distance += get_distance_between(&current_char, &c) as u32;
        current_char = c;
    }

    println!("Robot traveled a distance of {}", traveled_distance);
}

fn get_distance_between(from: &char, to: &char) -> u8 {
    let from_index = VALID_CHARS.iter().position(|&r| r == *from).unwrap() as u8;
    let to_index = VALID_CHARS.iter().position(|&r| r == *to).unwrap() as u8;

    if from_index > to_index {
        return VALID_CHARS.len() as u8 - from_index + to_index;
    } else if from_index == to_index {
        return VALID_CHARS.len() as u8;
    } else {
        return to_index - from_index;
    }
}
