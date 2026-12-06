use std::println;
use std::cmp;

pub fn how_many_squares_in_forest(input_data: String) -> Option<u64> {
    println!("Hello Day 3");

    // Plan is to iterate over every position in grid (except last col and row)
    // and if there is a tree there use it as the top-left of the square
    // Then iterate across to find trees, for every match check the last 
    // two corresponding spots to determine if there is a square

    let forest_grid = create_grid(input_data);

    // println!("{:?}", forest_grid);

    let forest_width = forest_grid[0].len();
    let forest_length = forest_grid.len();

    let mut num_of_squares: u64 = 0;

    //Iterate over every spot except last row and col
    for (row_i, row) in forest_grid.iter().enumerate() {
        if row_i == forest_length - 1 { continue; }
        for (col_i, _col) in row.iter().enumerate() {
            if col_i == forest_width - 1 { continue; }

            if forest_grid[row_i][col_i] {
                for potential_square_length in 1..cmp::min(forest_length - col_i, forest_width - row_i) {
                    if forest_grid[row_i][col_i + potential_square_length] &&
                        forest_grid[row_i + potential_square_length][col_i] &&
                        forest_grid[row_i + potential_square_length][col_i + potential_square_length] {
                            num_of_squares += 1;
                        }
                }
            }
        }
    } 

    Some(num_of_squares)
}

pub fn how_many_squares_in_nongrid_forest(input_data: String) -> Option<u64> {
    println!("Hello Day 3");

    // Plan is to iterate over every position in grid (except last col and row)
    // and if there is a tree there use it as the "top-left" of the square
    // Then iterate across to find trees, for every match check the last 
    // two corresponding spots to determine if there is a square

    //For non-grid need to check the grid of all squares offset by < 90degrees
    //Use a side_step and vert_step to check this grid

    //Limit these steps by what will still fit in forest 

    let forest_grid = create_grid(input_data);

    // println!("{:?}", forest_grid);

    let forest_width = forest_grid[0].len();
    let forest_length = forest_grid.len();

    let mut num_of_squares: u64 = 0;

    //Iterate over every spot except last row and col
    for (row_i, row) in forest_grid.iter().enumerate() {
        if row_i == forest_length - 1 { continue; }
        for (col_i, _col) in row.iter().enumerate() {
            if col_i == forest_width - 1 { continue; }

            if forest_grid[row_i][col_i] {
                // At each TL tree there exists a max side_step and vert_step
                // println!("Tree at {},{}",row_i, col_i);

                // Start with normal grid aligned square since it is the 'tightest' fit and don't go past bounds of forest
                for side_step in 1..cmp::min(forest_length - col_i, forest_width - row_i) {

                    // All rotated offsets using the vert_step must keep the BR tree from going past end of forest and
                    // BL tree from pushing to the left of forest
                    let max_potential_square_vert_step = cmp::min(col_i, forest_length - row_i - side_step - 1);
                    
                    for vert_step in 0..max_potential_square_vert_step+1 {
                        // println!("Check offset {},{}", side_step, vert_step);
                        // The 3 other corners of this diagnol square
                        if forest_grid[row_i+vert_step][col_i+side_step] &&
                          forest_grid[row_i+vert_step+side_step][col_i+side_step-vert_step] &&
                          forest_grid[row_i+side_step][col_i-vert_step] {
                              num_of_squares += 1;
                          }
                    }
                }
            }
        }
    } 

    Some(num_of_squares)
}


fn create_grid(input_forest: String) -> Vec<Vec<bool>> {
    input_forest.lines().map(|line| line.chars().map(|c| c == '#').collect()).collect()
}