use std::{ops::Div, println, fs};

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut buttons: Vec<String> = Vec::new();
    let mut possible_numbers: Vec<u32> = Vec::new();

    for button in input_file_content.split_whitespace() {
        buttons.push(button.to_string());
    }

    for button in buttons.clone() {
        let mut current_display: String = "0".to_string();
        current_display = apply_button(&button, current_display);
        let outcome = current_display.parse().unwrap_or(0);
        if !possible_numbers.contains(&outcome) {
            possible_numbers.push(outcome);
        }
    }

    for first_button in buttons.clone() {
        for second_button in buttons.clone() {
            let mut current_display: String = "0".to_string();
            current_display = apply_button(&first_button, current_display);
            current_display = apply_button(&second_button, current_display);
            let outcome = current_display.parse().unwrap_or(0);
            
            if !possible_numbers.contains(&outcome) {
                possible_numbers.push(outcome);
            }
        }
    }

    for first_button in buttons.clone() {
        for second_button in buttons.clone() {
            for third_button in buttons.clone() {
                let mut current_display: String = "0".to_string();
                current_display = apply_button(&first_button, current_display);
                current_display = apply_button(&second_button, current_display);
                current_display = apply_button(&third_button, current_display);
                let outcome = current_display.parse().unwrap_or(0);
                
                if !possible_numbers.contains(&outcome) {
                    possible_numbers.push(outcome);
                }
            }
        }
    }

    println!("{}", possible_numbers.iter().sum::<u32>());
}

fn apply_button(button_text: &str, input_display: String) -> String {
    let button_content = button_text.replace("[", "").replace("]", "");
    let mut current_display = input_display;
    if button_content.len() == 1 {
        if current_display == "0" {
            current_display = button_content;
        } else {
            current_display.push_str(&button_content);
        }
    } else if button_content.len() == 2 {
        let operator = button_content.chars().nth(0).unwrap();
        let number = button_content.chars().nth(1).unwrap().to_digit(10).unwrap_or(1);
        let current_number = current_display.parse::<u32>().unwrap_or(0);

        match operator {
            '*' => {
                let new_number = number * current_number;
                current_display = new_number.to_string();
            }
            '/' => {
                let new_number = current_number.div(number);
                current_display = new_number.to_string();
            }
            _ => {
                println!("Invalid button!!!");
            }
        }
    } else if button_content == "bksp" {
        let mut current_chars = current_display.chars();
        current_chars.next_back();
        current_display = current_chars.as_str().to_string();
    } else if button_content == "oct" {
        let current_number = current_display.parse::<u32>().unwrap();
        current_display = format!("{current_number:o}");
    } else { // button is replace
        let from = button_content.chars().nth(0).unwrap();
        let to = button_content.chars().nth(3).unwrap();

        current_display = current_display.replace(&from.to_string(), &to.to_string());
    }

    if current_display == "" {
        current_display = "0".to_string();
    }

    return current_display;
}
