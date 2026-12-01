use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = get_input_string()?;
    let lines = input.split("\n");

    let mut list_of_numbers: Vec<i64> = Vec::new();

    for line in lines {
        list_of_numbers.push(match line.parse::<i64>() {
            Ok(number) => number,
            Err(e) => {
                return Err(format!("Error parsing input: {}", e).into());
            }
        });
    }

    let mut map: HashMap<&i64, i64> = HashMap::new();
    for x in &list_of_numbers {
        *map.entry(x).or_default() += 1;
    }

    let first: i64 = get_least_prominent_number_in_map(&map);
    map.remove_entry(&first);
    let second: i64 = get_least_prominent_number_in_map(&map);
    map.remove_entry(&second);
    let third: i64 = get_least_prominent_number_in_map(&map);

    println!(
        "{}*{}*{}={}",
        first,
        second,
        third,
        (first * second * third)
    );

    Ok(())
}

fn get_input_string() -> Result<String, Box<dyn Error>> {
    let input: &str = include_str!("../../input.txt");
    Ok(input.to_owned())
}

fn get_least_prominent_number_in_map(map: &HashMap<&i64, i64>) -> i64 {
    let mut candidate: (&&i64, &i64) = (&&i64::MAX, &i64::MAX);
    for y in map {
        if y.1 < candidate.1 {
            candidate = y;
        }
    }

    **candidate.0
}
