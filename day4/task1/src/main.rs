use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = get_input_string()?;
    let lines = input.split("\n");

    let mut barcodes: Vec<Vec<char>> = Vec::new();

    for line in lines {
        let mut line_list: Vec<char> = Vec::new();
        for char in line.chars() {
            line_list.push(char);
        }
        barcodes.push(line_list);
    }

    let mut total_cost = 0;

    for barcode in barcodes {
        for window_size in 1..barcode.len() + 1 {
            let mut window_chars: Vec<char> = Vec::new();
            for i in 0..window_size {
                window_chars.push(barcode[i]);
            }

            for i in 0..window_size {
                if window_chars[i] == '?' {
                    window_chars[i] = get_next_char_at_window_pos(window_size, i, &barcode)
                }
            }

            if does_this_pattern_fit(&window_chars, &barcode) {
                println!(
                    "Pattern: {} fits into {}, with cost of {window_size}",
                    window_chars.iter().cloned().collect::<String>(),
                    barcode.iter().cloned().collect::<String>()
                );
                total_cost += window_size;

                break;
            }
        }
    }

    println!("Total cost: {}", total_cost);

    Ok(())
}

fn get_input_string() -> Result<String, Box<dyn Error>> {
    let input: &str = include_str!("../../input.txt");
    Ok(input.to_owned())
}

fn does_this_pattern_fit(pattern: &Vec<char>, base: &Vec<char>) -> bool {
    let mut pattern_pos: usize = 0;
    for base_char in base {
        if pattern[pattern_pos] != *base_char && *base_char != '?' {
            return false;
        }

        pattern_pos += 1;
        if pattern_pos >= pattern.len() {
            pattern_pos = 0;
        }
    }

    return true;
}

fn get_next_char_at_window_pos(window_size: usize, window_index: usize, base: &Vec<char>) -> char {
    if window_index + window_size >= base.len() {
        return 'r';
    } else {
        // Find next non ? at index in all next windows

        let mut multiplier = 1;
        loop {
            if window_index + (window_size * multiplier) >= base.len() {
                return 'r';
            }
            if base[window_index + (window_size * multiplier)] == '?' {
                multiplier += 1;
                continue;
            }
            return base[window_index + (window_size * multiplier)];
        }
    }
}
