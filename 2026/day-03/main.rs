use std::fs;

fn main() {
    let text = fs::read_to_string("advent_of_code/input/day3.txt").unwrap();
    //let text = fs::read_to_string("advent_of_code/input/day3_test.txt").unwrap();
    let text_vec: Vec<&str> = text.lines().collect();
    let mut input: Vec<Vec<char>> = Vec::new();

    let mut squares = 0;

    for i in text_vec.iter() {
        let line: Vec<char> = i.chars().collect();
        input.push(line);
    }

    //println!("{:?}", input);

    for y in input.iter().enumerate() {
        for x in y.1.iter().enumerate() {
            //println!("Char: {}", input[y.0][x.0]);
            let e = x.1;
            let mut e_row: Vec<i32> = Vec::new();

            if e == &'#' {
                let mut counter = 0;
                for z in x.0 + 1..=y.1.len() - 1 {
                    counter += 1;
                    if input[y.0][z] == '#' {
                        if counter > 0 {
                            e_row.push(counter);
                        }
                    }
                }

                //println!("{:?}", e_row);

                for r in e_row.iter() {
                    let d: usize = *r as usize;

                    if y.0 + d >= input.len() || x.0 + d >= y.1.len() {
                        continue;
                    }

                    //println!("Oben links: {}, Unten links: {}, Oben rechts: {}, Unten rechts: {}", input[x.0][y.0], input[x.0 + d][y.0], input[x.0][y.0 + d], input[x.0 + d][y.0 + d]);

                    if input[y.0][x.0] == '#'
                        && input[y.0 + d][x.0] == '#'
                        && input[y.0][x.0 + d] == '#'
                        && input[y.0 + d][x.0 + d] == '#'
                    {
                        squares += 1
                    };
                }
            }
        }
    }

    println!("Squares: {}", squares);
}
