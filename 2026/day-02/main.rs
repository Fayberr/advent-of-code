use std::fs;

fn main() {
    let input = fs::read_to_string("advent_of_code/input/day2.txt").unwrap();
    let instructions: Vec<char> = input.chars().collect();

    let path: Vec<char> = "roygbv".chars().collect();

    let mut total_steps: i32 = 0;
    let mut current_pos: &char;

    current_pos = &path[0];
    println!("\nCurrent Pos {}", current_pos);

    for i in instructions.iter() {
        let mut steps_needed: i32 = 0;

        println!("--- for i pass ---");
        println!("{} -> {}", current_pos, i);

        let index = find_index(i, &path);
        println!("Needed index: {}", index);

        let pos_index = find_index(&current_pos, &path);
        println!("Position index: {}", pos_index);

        if i == current_pos {
            steps_needed += 6
        } else {
            steps_needed = index as i32 - pos_index as i32;
        }

        if steps_needed < 0 {
            steps_needed += 6
        }
        println!("Steps to instruction: {}", steps_needed);

        if total_steps + steps_needed < total_steps {
            panic!("Something went wrong.")
        }

        println!("Stepped {} Steps", steps_needed);

        total_steps += steps_needed;
        println!("Current total steps: {}", total_steps);

        current_pos = i;
        println!("Current Pos: {}", current_pos);
    }

    println!("\n\n\nTotal Steps needed: {}\n\n\n", total_steps);
}

fn find_index(char_to_search: &char, vector: &Vec<char>) -> usize {
    if vector.is_empty() {
        panic!("Panic")
    };
    for (i, char) in vector.iter().enumerate() {
        if char == char_to_search {
            return i;
        }
    }

    unreachable!("");
}
