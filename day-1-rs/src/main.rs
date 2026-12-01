use std::{fs, println};
use std::collections::HashMap;

struct Occurance(u16, u8);

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut occurances: HashMap<u16, u8> = HashMap::new();

    for line in input_file_content.split("\n") {
        if line == "" {continue;}
        let id: u16 = line.parse().unwrap();
        *occurances.entry(id).or_insert(0) += 1;
    }

    let mut vec: Vec<Occurance> = Vec::new();

    for (id, count) in occurances {
        vec.push(Occurance(id, count));
    }

    vec.sort_by(|a, b| b.1.cmp(&a.1));
    analyze_list(&vec);

    vec.sort_by(|a, b| a.1.cmp(&b.1));
    analyze_list(&vec);
}

fn analyze_list(list: &Vec<Occurance>) {
    let first: u16 = list[0].0;
    let second: u16 = list[1].0;
    let third: u16 = list[2].0;

    let result: u32 = (first as u32) * (second as u32) * (third as u32);
    println!("Top three in list give: {}", result);
}