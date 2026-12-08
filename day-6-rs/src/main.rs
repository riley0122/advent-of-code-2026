use std::{collections::{BTreeMap}, fs, println};

use crate::direction::RIGHT;

enum direction {
    UP,
    DOWN,
    LEFT,
    RIGHT,
}

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut ids: Vec<u32> = Vec::new();
    let mut connections: BTreeMap<u32, Vec<u32>> = BTreeMap::new();

    for instruction in input_file_content.split_whitespace() {
        let starting_id = instruction.split("-").collect::<Vec<&str>>()[0].parse::<u32>().unwrap();
        let other_ids = instruction.split("-").collect::<Vec<&str>>()[1].split(",").collect::<Vec<&str>>();

        if !ids.contains(&starting_id) {
            ids.push(starting_id);
        }

        for id in other_ids {
            let numerical_id: u32 = id.parse().unwrap();

            if numerical_id != starting_id && !connections.entry(starting_id).or_insert(Vec::new()).contains(&numerical_id) {
                connections.entry(starting_id).or_insert(Vec::new()).push(numerical_id);
            }
            if numerical_id != starting_id && !connections.entry(numerical_id).or_insert(Vec::new()).contains(&starting_id) {
                connections.entry(numerical_id).or_insert(Vec::new()).push(starting_id);
            }
            
            if !ids.contains(&numerical_id) {
                ids.push(numerical_id);
            }
        }
    }

    let side_length = (ids.len() as f32).sqrt() as usize;

    let mut grid: Vec<Vec<u32>> = Vec::new();

    for x in 0..side_length {
        grid.push(Vec::new());
        for _y in 0..side_length {
            grid[x].push(0);
        }
    }

    let mut corners = connections.iter().filter(|(_id, connection_list)| connection_list.len() == 2);

    grid[0][0] = *(corners.nth(0).unwrap().0);

    let mut available = connections.clone();
    available.remove(&grid[0][0]);

    let mut x = 1;
    let mut y = 0;
    let mut inset = 0;
    let mut dir = RIGHT;
    
    while available.len() > 0 && x < side_length && y < side_length {
        if (x, y) == (0, 0) {continue;}
        let mut options = available.clone();

        let neighbours = get_neighbours((x, y), side_length);
        for neighbour in neighbours {
            let neighbour_value = grid[neighbour.0][neighbour.1];
            if neighbour_value == 0 {continue;}
            options.retain(|_, n_connections| n_connections.contains(&neighbour_value));
        }

        if x == 0 || y == 0 || x == side_length - 1 || y == side_length - 1 {
            options.retain(|_, n_connections| n_connections.len() <= 3);
        }

        if (x, y) == (0, side_length - 1) || (x, y) == (side_length - 1, 0) || (x, y) == (side_length - 1, side_length - 1) {
            options.retain(|_, n_connections| n_connections.len() == 2);
        }

        if options.len() == 0 {
            println!("Couldnt find a solution for this orientation.");
            return;
        }

        let candidate = *(options.iter().nth(0).unwrap().0);
        available.remove(&candidate);
        grid[x][y] = candidate;

        match dir {
            direction::RIGHT => {
                if x >= side_length - 1 - inset {
                    dir = direction::DOWN;
                    y += 1;
                } else {
                    x += 1;
                }
            }
            direction::DOWN => {
                if y >= side_length - 1 - inset {
                    dir = direction::LEFT;
                    x -= 1;
                } else {
                    y += 1;
                }
            }
            direction::LEFT => {
                if x <= 0 + inset {
                    dir = direction::UP;
                    inset += 1;
                    y -= 1;
                } else {
                    x -= 1;
                }
            }
            direction::UP => {
                if y <= 0 + inset {
                    dir = direction::RIGHT;
                    x += 1;
                } else {
                    y -= 1;
                }
            }
        }
    }

    println!("Center: {}", grid[side_length / 2][side_length / 2]);


    for y in 0..side_length {
        for x in 0..side_length {
            if grid[x][y] == 2026 {
                println!("Found 2026 at {},{}", x, y);
                break;
            }
        }
    }
}

fn get_neighbours(pos: (usize, usize), max_size: usize) -> Vec<(usize, usize)>{
    let mut neighbours: Vec<(usize, usize)> = Vec::new();

    if pos.0 > 0{
        neighbours.push((pos.0 - 1, pos.1));
    }

    if pos.1 > 0 {
        neighbours.push((pos.0, pos.1 - 1));
    }

    if pos.0 < max_size - 1 {
        neighbours.push((pos.0 + 1, pos.1));
    }

    if pos.1 < max_size - 1 {
        neighbours.push((pos.0, pos.1 + 1));
    }

    return neighbours;
}
