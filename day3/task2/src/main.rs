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

        if size_to_check >= grid.iter().len() && size_to_check >= grid.len() {
            break;
        }

        for i in 0..size_to_check {
            let forward = i;
            let right = size_to_check - i;

            if walk_and_check(
                forward.try_into().unwrap(),
                right.try_into().unwrap(),
                grid,
                (x.try_into().unwrap(), y.try_into().unwrap()),
            ) {
                count_of_squares += 1;
            }
        }
    }

    count_of_squares
}

fn check_ahead(x: i32, y: i32, grid: &[Vec<bool>]) -> bool {
    let loc_x: usize = match x.try_into() {
        Ok(value) => value,
        Err(_) => {
            return false;
        }
    };
    let loc_y: usize = match y.try_into() {
        Ok(value) => value,
        Err(_) => {
            return false;
        }
    };
    if loc_x >= grid.iter().len() {
        return false;
    }

    if loc_y >= grid[0].len() {
        return false;
    }

    true
}

fn walk_and_check(forward: i32, right: i32, grid: &[Vec<bool>], startingpos: (i32, i32)) -> bool {
    let mut next_y = startingpos.1;
    let mut next_x = startingpos.0;

    next_y += forward;
    next_x += right;

    if !check_ahead(next_x, next_y, grid) || !grid[next_x as usize][next_y as usize] {
        return false;
    }

    next_y -= right;
    next_x += forward;

    if !check_ahead(next_x, next_y, grid) || !grid[next_x as usize][next_y as usize] {
        return false;
    }

    next_y -= forward;
    next_x -= right;

    if !check_ahead(next_x, next_y, grid) || !grid[next_x as usize][next_y as usize] {
        return false;
    }

    true
}
