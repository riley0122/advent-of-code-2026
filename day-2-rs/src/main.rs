use std::{collections::HashMap, fs, println};

pub const VALID_CHARS: [char;6] = ['o', 'y', 'g', 'b', 'v', 'r'];

struct CharacterCount(char, u16);

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut traveled_distance: u32 = 0;
    let mut current_char = 'r';

    let characters =  input_file_content.chars();

    for c in characters.clone() {
        if !VALID_CHARS.iter().any(|e| c == *e) {continue;};
        traveled_distance += get_distance_between(&current_char, &c) as u32;
        current_char = c;
    }

    /* Part 1 */ 
    println!("Robot traveled a distance of {}", traveled_distance);

    /* Part 2 */
    let mut char_map: HashMap<char, u16> = HashMap::new();

    for c in characters {
        *char_map.entry(c).or_insert(0) += 1;
    }

    let mut chars: Vec<CharacterCount> = Vec::new();

    for c in VALID_CHARS {
        if !char_map.contains_key(&c) { continue; }
        chars.push(CharacterCount(c, *char_map.get(&c).unwrap()));
    }

    chars.sort_by(|a, b| get_index_of(&b.0).cmp(&get_index_of(&a.0)));

    traveled_distance = 0;
    current_char = 'r';
    for c in chars {
        for _ in 0..c.1 {
            traveled_distance += get_distance_between(&current_char, &c.0) as u32;
            current_char = c.0;
        }
    }

    println!("Farthest robot travel with list is {}", traveled_distance);
}

fn get_index_of(c: &char) -> u8 {
    return VALID_CHARS.iter().position(|&r| r == *c).unwrap() as u8;
}

fn get_distance_between(from: &char, to: &char) -> u8 {
    let from_index = get_index_of(&from);
    let to_index = get_index_of(&to);

    if from_index > to_index {
        return VALID_CHARS.len() as u8 - from_index + to_index;
    } else if from_index == to_index {
        return VALID_CHARS.len() as u8;
    } else {
        return to_index - from_index;
    }
}
