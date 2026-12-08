use std::{fs, println};

enum InstructionType {
    SET, // (at x) set position directly
    BETWEEN, // (between x) set position between 2 points
    DIFF, // (x from) set at distance relative to other
}

struct Instruction {
    for_id: String,
    first: String,
    second: String,
    typ: InstructionType,
    from: Option<String>
}

struct Point {
    id: String,
    x: u32,
    y: u32,
}

fn parse_instruction(instruction_str: String) -> Option<Instruction> {
    let parts: Vec<&str> = instruction_str.split_whitespace().collect();

    let id = parts[0].to_string();
    let typ;
    let first;
    let second;
    let mut from = None;

    if parts[2] == "between" {
        typ = InstructionType::BETWEEN;
        first = parts[3].to_string();
        second = parts[5].to_string();
    } else if parts[2] == "at" {
        typ = InstructionType::SET;
        let mut coords = parts[3].split(",");
        first = coords.next().unwrap().to_string();
        second = coords.next().unwrap().to_string();
    } else if parts[3] == "from" {
        typ = InstructionType::DIFF;
        let mut coords = parts[2].split(",");
        first = coords.next().unwrap().to_string();
        second = coords.next().unwrap().to_string();
        from = Some(parts[4].to_string());
    } else {
        println!("Invalid instruction type!");
        return None;
    }

    Some(Instruction {
        for_id: id,
        first,
        second,
        typ,
        from
    })
}

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut instructions: Vec<Instruction> = Vec::new();

    for instruction in input_file_content.split("\n") {
        instructions.push(parse_instruction(instruction.to_string()).unwrap());
    }

    let mut points: Vec<Point> = Vec::new();

    while instructions.iter().find(|&x| -> bool {return x.for_id == "SHOVEL"}).is_some() {
        let mut processed_instructions: Vec<String> = Vec::new();

        for instruction in &instructions {
            match instruction.typ {
                InstructionType::BETWEEN => {
                    if points.iter().find(|&x| x.id == instruction.first).is_none()
                    || points.iter().find(|&x| x.id == instruction.second).is_none() {
                        continue;
                    }
                    let target_a_point = points.iter().find(|&x| x.id == instruction.first).unwrap();
                    let target_b_point = points.iter().find(|&x| x.id == instruction.second).unwrap();

                    let new_x = (target_a_point.x + target_b_point.x) / 2;
                    let new_y = (target_a_point.y + target_b_point.y) / 2;

                    points.push(Point {
                        id: instruction.for_id.to_string(),
                        x: new_x as u32,
                        y: new_y as u32,
                    });
                }
                InstructionType::DIFF => {
                    if instruction.from.is_none() 
                    || points.iter().find(|&x| x.id == instruction.from.to_owned().unwrap()).is_none() {
                        continue;
                    }
                    let target_point = points.iter().find(|&x| x.id == instruction.from.to_owned().unwrap()).unwrap();
                    let new_x = target_point.x as i32 + instruction.first.parse::<i32>().unwrap_or(0);
                    let new_y = target_point.y as i32 + instruction.second.parse::<i32>().unwrap_or(0);

                    points.push(Point {
                        id: instruction.for_id.to_string(),
                        x: new_x as u32,
                        y: new_y as u32,
                    });
                }
                InstructionType::SET => {
                    points.push(Point {
                        id: instruction.for_id.to_string(),
                        x: instruction.first.parse().unwrap(),
                        y: instruction.second.parse().unwrap(),
                    });
                }
            }

            processed_instructions.push(instruction.for_id.to_string());
        }

        for instruction in processed_instructions {
            let instruction_index = instructions.iter().position(|x| x.for_id == instruction).unwrap();
            instructions.remove(instruction_index);
        }
    }

    let shovel = points.iter().find(|x| x.id == "SHOVEL").unwrap();
    println!("shovel! {},{}", shovel.x, shovel.y);
}
