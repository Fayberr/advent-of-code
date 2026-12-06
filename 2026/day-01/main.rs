use std::fs;
use std::collections::HashMap;

fn main() {
    let content = fs::read_to_string("input_day1.txt").unwrap();

    let mut numbers: Vec<i32> = Vec::new();

    for line in content.lines() {
        numbers.push(line.parse().unwrap())
    }

    let mut number_counts: HashMap<i32, i32> = HashMap::new();

    for num in numbers {
        if number_counts.contains_key(&num) {
            let value = number_counts.get(&num).unwrap();

            number_counts.insert(num, value+1);
        } else {
             number_counts.insert(num, 1);
        }
    }

    //println!("{:?}", number_counts);

    let mut numbers_sorted: Vec<(&i32, &i32)> = number_counts.iter().collect();

    numbers_sorted.sort_by_key(|num| num.1);
    numbers_sorted.reverse();

    let mut top_three_nums: Vec<i32> = Vec::new();

    for num in &numbers_sorted[..3] {
        println!("{}: {}", num.0, num.1);
        top_three_nums.push(*num.0)
    }

    let [x, y, z] = top_three_nums[..3] else { panic!("Couldnt Destrcture numbers from Vector.");};


    println!("{} x {} x {} = {}", x, y, z, x * z * y)

}
