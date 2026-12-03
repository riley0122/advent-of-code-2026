use std::{fs, println};

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut forest: Vec<Vec<char>> = Vec::new();

    for line in input_file_content.split("\n") {
        let mut this_line: Vec<char> = Vec::new();
        for c in line.chars() {
            if c == '.' {
                this_line.push('.');
            } else if c == '#' {
                this_line.push('#');
            } else {
                println!("Got invalid character!");
            }
        }
        forest.push(this_line);
    }

    let width: usize = forest[0].len();

    let mut square_count: u16 = 0;
    for row_index in 0..forest.len() {
        let row = &forest[row_index];
        for spot_index in 0..width {
            if row[spot_index] != '#' { continue; }
            for size_option in 1..(width - spot_index) {
                let right_index: usize = (&spot_index + size_option).into();
                if row[right_index] != '#' {continue;}
                let bottom_row_index: usize = (row_index + size_option).into();
                if &bottom_row_index >= &forest.len() {continue;}
                let bottom_row = &forest[bottom_row_index];
                if bottom_row[spot_index] != '#' { continue; }
                if bottom_row[right_index] != '#' { continue; }
                square_count += 1;
            }
        }
    }

    println!("Ammount of found squares {}", square_count);

    for current_row in 0..forest.len() {
        for current_spot in 0..forest[current_row].len() {
            if forest[current_row][current_spot] != '#' { continue; }

            for size_option in 1..width {
                for offset_option in 1..width {
                    if offset_option > size_option {continue;}

                    // Check top right
                    let top_right_row = current_row + offset_option;
                    let top_right_spot = current_spot + size_option - offset_option;
                    if top_right_row >= forest.len() {continue;}
                    if top_right_spot >= forest[top_right_row].len() {continue;}
                    if forest[top_right_row][top_right_spot] != '#' {continue;}
                    
                    // Check bottom right
                    if offset_option > top_right_spot {continue;}
                    let bottom_right_row = top_right_row + size_option - offset_option;
                    let bottom_right_spot = top_right_spot - offset_option;
                    if bottom_right_row >= forest.len() {continue;}
                    if bottom_right_spot >= forest[bottom_right_row].len() {continue;}
                    if forest[bottom_right_row][bottom_right_spot] != '#' {continue;}

                    // check bottom left
                    if offset_option > bottom_right_row {continue;}
                    if size_option - offset_option > bottom_right_spot {continue;}
                    let bottom_left_row = bottom_right_row - offset_option;
                    let bottom_left_spot = bottom_right_spot - (size_option - offset_option);
                    if bottom_left_row >= forest.len() {continue;}
                    if bottom_left_spot >= forest[bottom_left_row].len() {continue;}
                    if forest[bottom_left_row][bottom_left_spot] != '#' {continue;}

                    // check if first is actually first
                    if (current_row, current_spot) >= (top_right_row, top_right_spot) {continue;}
                    if (current_row, current_spot) >= (bottom_right_row, bottom_right_spot) {continue;}
                    if (current_row, current_spot) >= (bottom_left_row, bottom_left_spot) {continue;}
                    
                    square_count += 1;
                }
            }
        }
    }

    println!("Ammount of found squares {}", square_count);
}
