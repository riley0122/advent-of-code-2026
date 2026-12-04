use std::fs;

const MAX_PATTERN_LENGTH: usize = 32;

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut total_size: u32 = 0;

    for input_str in input_file_content.split("\n") {
        let input = input_str.as_bytes();

        for pattern_length in 1..MAX_PATTERN_LENGTH {
            let mut pattern: Vec<char> = Vec::new();
            for _ in 0..pattern_length {
                pattern.push('?');
            }
    
            let mut pattern_length_is_possible = true;
    
            for slice_index in 0..input.len().div_ceil(pattern_length) {
                for pattern_index in 0..pattern_length {
                    let input_index: usize = pattern_index + (slice_index * pattern_length);
                    if input_index >= input.len() {continue;}
                    
                    if pattern[pattern_index] != '?' {
                        if input[input_index] as char != '?' && input[input_index] as char != pattern[pattern_index] {
                            pattern_length_is_possible = false;
                            break;
                        }
                        continue;
                    }
    
                    if input[input_index] as char != '?' {
                        pattern[pattern_index] = input[input_index] as char;
                        continue;
                    }
                }
    
                if !pattern_length_is_possible {
                    break;
                }
            }
    
            if pattern_length_is_possible {
                total_size += pattern_length as u32;
                break;
            }
        }
    }

    println!("Total instructions: {}", total_size);
}
