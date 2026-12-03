use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = get_input_string()?;

    let mut list_of_instructions: Vec<char> = Vec::new();

    //TODO: Is there a function to do string to Vec<char> ? maybe
    for char in input.chars() {
        list_of_instructions.push(char);
    }

    list_of_instructions.sort_by_key(|c| get_weight_of_char(*c));

    let mut last_pos_char: char = 'r';
    let mut total_distance: i64 = 0;
    for instruction in list_of_instructions {
        total_distance += get_distance(&last_pos_char, &instruction);
        last_pos_char = instruction;
    }

    println!("Total distance traveled: {total_distance}");

    Ok(())
}

fn get_input_string() -> Result<String, Box<dyn Error>> {
    let input: &str = include_str!("../../input.txt");
    Ok(input.to_owned())
}

fn get_distance(start: &char, goal: &char) -> i64 {
    let mut map: &str = "roygbvroygbv";

    let start_pos = map.find(*start).unwrap() + 1;
    map = &map[start_pos..];
    let goal_pos = map.find(*goal).unwrap();

    (goal_pos + 1).try_into().unwrap()
}

fn get_weight_of_char(c: char) -> u32 {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => 6,
    }
}
