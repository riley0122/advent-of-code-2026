use std::fs;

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
}
