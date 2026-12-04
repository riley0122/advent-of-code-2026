use std::fs;

const MAX_PATTERN_LENGTH: usize = 2048;

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut total_size: u32 = 0;
    let mut big_barcode: String = "".to_string();

    for barcode in input_file_content.split("\n") {
        total_size += process_barcode(&barcode.into());
        big_barcode += barcode.into();
    }

    println!("Total instructions: {}", total_size);

    let big_size = process_barcode(&big_barcode);
    println!("Total instructions: {}", big_size);
}

fn process_barcode(barcode: &String) -> u32 {
    let input = barcode.as_bytes();
    let mut size = 0;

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
            size += pattern_length as u32;
            break;
        }
    }

    return size;
}