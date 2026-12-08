use std::{println};

const SEED: &str = "vgbkdrqc";
const PASS_START: usize = 1279;
const PASS_LEN: usize = 16;

fn main() {
    let mut current_pass: String = SEED.to_string();

    let mut n: usize = 1;
    while current_pass.len() <= PASS_START + PASS_LEN {
        let new_bit = &current_pass[(n-1)..][..(n)];
        let reversed: String = new_bit.chars().rev().collect();
        current_pass.push_str(&reversed);
        n += 1;
    }

    let slice = &current_pass[(PASS_START - 1)..][..(PASS_LEN)];
    println!("Password: {}", slice);
}