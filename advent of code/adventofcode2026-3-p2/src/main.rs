use std::fs;

fn main() {
    let contents = fs::read_to_string("input.txt")
    .expect("Failedto read file");

    let mut squares_count: u32 = 0;


    let mut tree_map: Vec<Vec<char>> = Vec::new();

    for line in contents.lines() {
        let row: Vec<char> = line.chars().collect(); 
        tree_map.push(row);
    }

    

    let tree_iter = tree_map.iter().enumerate();

    for (row_index, entire_row) in tree_iter {      
        for (column_index, &value1) in entire_row.iter().enumerate() {
            if value1 == '.' {
                
                println!("Value: {value1} in Co-ordinates: (row:{row_index},column:{column_index})");
                continue
            } else {
                println!("Value: {value1} in Co-ordinates: (row:{row_index},column:{column_index})");


                for (row_index2, entire_row) in tree_map.iter().enumerate().skip(row_index) {
                    for (column_index2, &value2) in entire_row.iter().enumerate() {
                            
                        if (row_index2, column_index2) <= (row_index, column_index){
                            println!("skippu");
                            continue;
                        }

                        if value2 == '.'{
                            continue;
                        }


                        let square_horizontal_distance_change = column_index2 as i32 - column_index as i32;
                        let square_vertical_distance_change = row_index2 as i32 - row_index as i32;


                        // let tree_map_height = tree_map.len();

                        let value3_row = row_index as i32 - square_horizontal_distance_change;
                        let value3_column = column_index as i32 + square_vertical_distance_change;

                        let value4_row = row_index2 as i32 - square_horizontal_distance_change;
                        let value4_column = column_index2 as i32 + square_vertical_distance_change;

                        let value3_row_alt = row_index as i32 + square_horizontal_distance_change;
                        let value3_column_alt = column_index as i32 - square_vertical_distance_change;

                        let value4_row_alt = row_index2 as i32 + square_horizontal_distance_change;
                        let value4_column_alt = column_index2 as i32 - square_vertical_distance_change;




                        // if value3_row < 0 || value3_row as usize >= tree_map.len() {
                        //     println!("hi lol");
                        //     continue;
                        // }
                        // if value4_row < 0 || value4_row as usize >= tree_map.len() {
                        //     println!("hi lol");
                        //     continue;
                        // }

                        // if value3_column < 0 || value3_column as usize >= entire_row.len() {
                        //     println!("yo method");
                        //     continue;
                        // }
                        // if value4_column < 0 || value4_column as usize >= entire_row.len() {
                        //     println!("yo method");
                        //     continue;
                        // }


                        
                        // if value3_row_alt < 0 || value3_row_alt as usize >= tree_map.len() {
                        //     println!("hi lol");
                        //     continue;
                        // }
                        // if value4_row_alt < 0 || value4_row_alt as usize >= tree_map.len() {
                        //     println!("hi lol");
                        //     continue;
                        // }

                        // if value3_column_alt < 0 || value3_column_alt as usize >= entire_row.len() {
                        //     println!("yo method");
                        //     continue;
                        // }
                        // if value4_column_alt < 0 || value4_column_alt as usize >= entire_row.len() {
                        //     println!("yo method");
                        //     continue;
                        // }

                        if value3_row >=0 && value3_row  < tree_map.len() as i32 && 
                           value4_row >=0 && value4_row < tree_map.len() as i32 && 
                           value3_column >=0 && value3_column < entire_row.len() as i32 && 
                           value4_column >=0 && value4_column < entire_row.len() as i32 {

                            let value3 = tree_map[value3_row as usize][value3_column as usize];
                            let value4 = tree_map[value4_row as usize][value4_column as usize];
                            
                            if value3 == '#' && value4 == '#'{
                                squares_count += 1;
                                println!("squares count: {squares_count}");
                            }
                            
                        }

                        if value3_row_alt >=0 && value3_row_alt  < tree_map.len() as i32 && 
                           value4_row_alt >=0 && value4_row_alt < tree_map.len() as i32 && 
                           value3_column_alt >=0 && value3_column_alt < entire_row.len() as i32 && 
                           value4_column_alt >=0 && value4_column_alt < entire_row.len() as i32 {

                            let value3 = tree_map[value3_row_alt as usize][value3_column_alt as usize];
                            let value4 = tree_map[value4_row_alt as usize][value4_column_alt as usize];
                            
                            if value3 == '#' && value4 == '#'{
                                squares_count += 1;
                                println!("squares count: {squares_count}");
                                
                            }

                        }

                        
                        // let value3 = tree_map[value3_row as usize][value3_column as usize];
                        // let value4 = tree_map[value4_row as usize][value4_column as usize];
                        // let value3_alt = tree_map[value3_row_alt as usize][value3_column_alt as usize];
                        // let value4_alt = tree_map[value4_row_alt as usize][value4_column_alt as usize];

                        // println!("tree map length {tree_map_height}");
                        // println!("Row: {row_index}, Column1: {column_index}, Column2: {column_index2}, square hori/vert distance change:({square_horizontal_distance_change},{square_vertical_distance_change})");


                        // println!("val3 ={value3} and val4={value4}");

                        // if value3 == '#' && value4 == '#'{
                        //     squares_count += 1;
                        //     println!("squares count: {squares_count}");
                            
                        // }
                        // if value3_alt == '#' && value4_alt == '#'{
                        //     squares_count += 1;
                        //     println!("squares count: {squares_count}");
                            
                        // }

                    }

                }
            }
            
        }
        let total_squares_count = squares_count / 4;
        println!("total square count: {total_squares_count}")
    }

}

// need to adjust code, so that instead of checking for trees only to the right on the map
// i need to check for trees in the REST of the map instead

// afterwards, i need to calculate the distance change to each next potential corner 
// e.g(2,3) for 2 to the right, 3 down

// and look for their opposite corners with opposite distance changes 
// e.g it would check for more trees (-3, -2)