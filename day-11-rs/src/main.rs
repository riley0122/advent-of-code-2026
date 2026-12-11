use std::fs;

const PI: isize = 2026;

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut acc: isize = PI;

    for line in input_file_content.split("\n") {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() < 5 || parts[0] != "acc" || parts[1] != "=" {
            continue;
        }

        let arg1 = parts[2];
        let arg1v: isize;
        let operator = parts[3];
        let arg2 = parts[4];
        let arg2v: isize;

        if arg1 == "acc" {arg1v = acc}
        else {arg1v = arg1.parse().unwrap_or(0)}

        if arg2 == "acc" {arg2v = acc}
        else {arg2v = arg2.parse().unwrap_or(0)}

        if parts.len() >= 9 && parts[5] == "if" {
            let i_arg1 = parts[6];
            let i_arg1v: isize;
            let i_operator = parts[7];
            let i_arg2 = parts[8];
            let i_arg2v: isize;

            if i_arg1 == "acc" {i_arg1v = acc}
            else {i_arg1v = i_arg1.parse().unwrap_or(0)}

            if i_arg2 == "acc" {i_arg2v = acc}
            else {i_arg2v = i_arg2.parse().unwrap_or(0)}

            match i_operator {
                ">" => {
                    if i_arg1v <= i_arg2v {continue;}
                }
                "<" => {
                    if i_arg1v >= i_arg2v {continue;}
                }
                _ => {}
            }
        }

        match operator {
            "-" => {
                acc = arg1v - arg2v;
            }
            "+" => {
                acc = arg1v + arg2v;
            }
            _ => {}
        }

        continue;
    }

    println!("Output ID {}", acc);
}
