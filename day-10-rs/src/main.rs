use std::{collections::VecDeque, fs};

#[derive(PartialEq, Eq, Clone, Copy, std::fmt::Debug)]
enum MazeNode {
    Path,
    OccupiedPath,
    Crystal,
    Shelter,
    OccupiedShelter
}

#[derive(PartialEq, Eq, Clone)]
struct MazeSpace {
    x: usize,
    y: usize,
    parent: Option<Box<MazeSpace>>,
    dir_to_get_here: char,
}

type Maze = Vec<Vec<MazeNode>>;

fn main() {
    let input_file_content = fs::read_to_string("input.txt").expect("Should have read input");

    let mut mazes: Vec<Maze> = Vec::new();

    let mut current_maze: Maze = Vec::new();
    for line in input_file_content.split("\n") {
        if line == "" {
            mazes.push(current_maze);
            current_maze = Vec::new();
        }

        let mut row_list: Vec<MazeNode> = Vec::new();

        for c in line.chars() {
            match c {
                '.' => {
                    row_list.push(MazeNode::Path);
                }
                '@' => {
                    row_list.push(MazeNode::OccupiedPath);
                }
                '#' => {
                    row_list.push(MazeNode::Crystal);
                }
                'S' => {
                    row_list.push(MazeNode::Shelter);
                }
                _ => {
                    continue;
                }
            }
        }

        current_maze.push(row_list);
    }

    let mut answer: usize = 0;

    for maze in mazes {
        let mut maze_len: usize = 0;

        for y in 0..maze.len() {
            for x in 0..maze[y].len() {
                let current_out = maze[y][x];

                if current_out != MazeNode::OccupiedPath {
                    continue;
                }

                // Found a robot
                let mut queue: VecDeque<MazeSpace> = VecDeque::new();
                let mut explored: Vec<(usize, usize)> = Vec::new();

                let this_space = MazeSpace { x, y, parent: None, dir_to_get_here: ' ' };
                explored.push((this_space.x, this_space.y));
                queue.push_back(this_space);

                while queue.len() > 0 {
                    let current = queue.pop_front().unwrap();
                    if maze[current.y][current.x] == MazeNode::Shelter {
                        let mut checking = current.clone();
                        let mut instructions: String = String::new();
                        while checking.parent.is_some() {
                            instructions.push(checking.dir_to_get_here);
                            checking = *checking.parent.unwrap();
                        }
                        instructions = instructions.chars().rev().collect();
                        println!("Instructions: {}", instructions);
                        maze_len += instructions.len();
                        break;
                    }

                    if current.y > 0 {
                        let top = MazeSpace {x: current.x, y: current.y - 1, parent: Some(Box::new(current.clone())), dir_to_get_here: 'U'};
                        if !explored.contains(&(top.x, top.y)) && (maze[top.y][top.x] == MazeNode::Path ||  maze[top.y][top.x] == MazeNode::Shelter) {
                            explored.push((top.x, top.y));
                            queue.push_back(top);
                        }
                    }

                    if current.y <= maze.len() {
                        let bottom = MazeSpace {x: current.x, y: current.y + 1, parent: Some(Box::new(current.clone())), dir_to_get_here: 'D'};
                        if !explored.contains(&(bottom.x, bottom.y)) && (maze[bottom.y][bottom.x] == MazeNode::Path ||  maze[bottom.y][bottom.x] == MazeNode::Shelter) {
                            explored.push((bottom.x, bottom.y));
                            queue.push_back(bottom);
                        }
                    }

                    if current.x > 0 {
                        let left = MazeSpace {x: current.x - 1, y: current.y, parent: Some(Box::new(current.clone())), dir_to_get_here: 'L'};
                        if !explored.contains(&(left.x, left.y)) && (maze[left.y][left.x] == MazeNode::Path ||  maze[left.y][left.x] == MazeNode::Shelter) {
                            explored.push((left.x, left.y));
                            queue.push_back(left);
                        }
                    }

                    if current.x <= maze[y].len() {
                        let right = MazeSpace {x: current.x + 1, y: current.y, parent: Some(Box::new(current.clone())), dir_to_get_here: 'R'};
                        if !explored.contains(&(right.x, right.y)) && (maze[right.y][right.x] == MazeNode::Path ||  maze[right.y][right.x] == MazeNode::Shelter) {
                            explored.push((right.x, right.y));
                            queue.push_back(right);
                        }
                    }
                }
            }
        }
        
        if answer == 0 {
            answer = maze_len;
        } else {
            answer *= maze_len;
        }
    }

    println!("Total length {}", answer);
}
