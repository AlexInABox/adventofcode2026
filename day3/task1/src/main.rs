use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = get_input_string()?;
    let lines = input.split("\n");

    let mut grid: Vec<Vec<bool>> = Vec::new();

    for line in lines {
        let mut converted_line: Vec<bool> = Vec::new();
        for char in line.chars() {
            if char == '#' {
                converted_line.push(true);
            } else {
                converted_line.push(false);
            }
        }
        grid.push(converted_line);
    }

    let width = grid[0].len();
    let height = grid.iter().len();

    let mut total_count_of_squares = 0;
    for i in 0..height {
        for u in 0..width {
            if grid[i][u] {
                println!("# at [{i}][{u}]");
                total_count_of_squares += get_count_of_squares(i, u, &grid);
            }
        }
    }
    println!("Found total count of squares: {}", total_count_of_squares);

    Ok(())
}

fn get_input_string() -> Result<String, Box<dyn Error>> {
    let input: &str = include_str!("../../input.txt");
    Ok(input.to_owned())
}

fn get_count_of_squares(x: usize, y: usize, grid: &[Vec<bool>]) -> i64 {
    let mut count_of_squares = 0;
    let mut size_to_check = 0;

    loop {
        size_to_check += 1;
        if (x + size_to_check >= grid.len()) || (y + size_to_check >= grid[0].len()) {
            break;
        }

        let bottom_left = grid[x + size_to_check][y];
        let top_right = grid[x][y + size_to_check];
        let bottom_right = grid[x + size_to_check][y + size_to_check];

        if bottom_left && top_right && bottom_right {
            count_of_squares += 1;
        }
    }

    count_of_squares
}
