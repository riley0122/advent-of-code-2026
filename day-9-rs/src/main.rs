use std::{fs, println};

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut board: Vec<Vec<char>> = Vec::new();

    for line in input_file_content.split_whitespace() {
        let mut this_line: Vec<char> = Vec::new();
        
        for shape in line.chars() {
            this_line.push(shape);
        } 

        board.push(this_line);
    }

    let mut board_has_canged = true;
    while board_has_canged {
        board_has_canged = false;

        for y in 0..board.len() {
            for x in 0..board[y].len() {
                if board[y][x] == '.' {
                    let mut has_to_have_top = false;
                    let mut can_have_top = true;
                    let mut has_to_have_bottom = false;
                    let mut can_have_bottom = true;
                    let mut has_to_have_left = false;
                    let mut can_have_left = true;
                    let mut has_to_have_right = false;
                    let mut can_have_right = true;

                    if y > 0 {
                        has_to_have_top = board[y - 1][x] == '|' || board[y - 1][x] == 'F' || board[y - 1][x] == '7';
                        can_have_top = board[y - 1][x] != '#' && board[y - 1][x] != '-' && board[y - 1][x] != 'L' && board[y - 1][x] != 'J';
                        has_to_have_top = has_to_have_top && can_have_top;
                    } else {
                        can_have_top = false;
                    }

                    if x > 0 {
                        has_to_have_left = board[y][x - 1] == '-' || board[y][x - 1] == 'F' || board[y][x - 1] == 'L';
                        can_have_left = board[y][x - 1] != '#' && board[y][x - 1] != '|' && board[y][x - 1] != 'J' && board[y][x - 1] != '7';
                        has_to_have_left = has_to_have_left && can_have_left;
                    } else {
                        can_have_left = false;
                    }

                    if y < board.len() - 1 {
                        has_to_have_bottom = board[y + 1][x] == '|' || board[y + 1][x] == 'L' || board[y + 1][x] == 'J';
                        can_have_bottom = board[y + 1][x] != '#' && board[y + 1][x] != '-' && board[y + 1][x] != 'F' && board[y + 1][x] != '7';
                        has_to_have_bottom = has_to_have_bottom && can_have_bottom;
                    } else {
                        can_have_bottom = false;
                    }

                    if x < board[y].len() - 1 {
                        has_to_have_right = board[y][x + 1] == '-' || board[y][x + 1] == '7' || board[y][x + 1] == 'J';
                        can_have_right = board[y][x + 1] != '#' && board[y][x + 1] != '|' && board[y][x + 1] != 'F' && board[y][x + 1] != 'L';
                        has_to_have_right = has_to_have_right && can_have_right;
                    } else {
                        can_have_right = false;
                    }

                    let has_to_count = has_to_have_top as u8 + has_to_have_bottom as u8 + has_to_have_left as u8 + has_to_have_right as u8;
                    if  has_to_count > 2 {
                        continue;
                    } else if has_to_have_bottom && has_to_have_top {
                        board_has_canged = true;
                        board[y][x] = '|';
                    } else if has_to_have_left && has_to_have_right {
                        board_has_canged = true;
                        board[y][x] = '-';
                    } else if has_to_have_bottom && has_to_have_right {
                        board_has_canged = true;
                        board[y][x] = 'F';
                    } else if has_to_have_bottom && has_to_have_left {
                        board_has_canged = true;
                        board[y][x] = '7';
                    } else if has_to_have_top && has_to_have_right {
                        board_has_canged = true;
                        board[y][x] = 'L';
                    } else if has_to_have_top && has_to_have_left {
                        board_has_canged = true;
                        board[y][x] = 'J';
                    } else if !can_have_top && !can_have_bottom {
                        board_has_canged = true;
                        board[y][x] = '-';
                    } else if !can_have_right && !can_have_left {
                        board_has_canged = true;
                        board[y][x] = '|';
                    } else if !can_have_top && !can_have_left {
                        board_has_canged = true;
                        board[y][x] = 'F';
                    } else if !can_have_top && !can_have_right {
                        board_has_canged = true;
                        board[y][x] = '7';
                    } else if !can_have_bottom && !can_have_left {
                        board_has_canged = true;
                        board[y][x] = 'L';
                    } else if !can_have_bottom && !can_have_right {
                        board_has_canged = true;
                        board[y][x] = 'J';
                    } 
                }
            }
        }
    }

    let mut print_time: usize = 0;

    for line_idx in 0..board.len() {
        let line = &board[line_idx];
        for c_idx in 0..line.len() {
            let c = line[c_idx];
            print!("{}", c);
            let mut add_time: usize = 0;
            match c {
                '|' => { add_time = 2; }
                '-' => { add_time = 3; }
                'F' => { add_time = 5; }
                '7' => { add_time = 7; }
                'L' => { add_time = 11; }
                'J' => { add_time = 13; }
                _ => {}
            }
            add_time *= 1 + line_idx + c_idx * 1000;
            print_time += add_time;
        }
        print!("\n");
    }

    println!("Total print time {} milliseconds", print_time);
}
