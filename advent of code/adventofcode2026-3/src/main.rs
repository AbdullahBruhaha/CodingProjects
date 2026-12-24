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

                for (column_index2, &value2) in entire_row.iter().enumerate().skip(column_index + 1) {
                    if value2 == '.'{
                        continue;
                    }
                    let square_length = column_index2 - column_index;

                    let bottom_row = row_index + square_length;
                    let tree_map_height = tree_map.len();
                    println!("tree map length {tree_map_height}");
                    println!("Row: {row_index}, Column1: {column_index}, Column2{column_index2}, length{square_length}, bottom row{bottom_row}");
                    if bottom_row >= tree_map.len() {
                        println!("hi lol");
                        continue;
                    }
                    
                    let value3 = tree_map[bottom_row][column_index];
                    let value4 = tree_map[bottom_row][column_index2];
                    println!("val3 ={value3} and val4={value4}");

                    if value3 == '#' && value4 == '#'{
                        squares_count += 1;
                        println!("squares count: {squares_count}")
                    
                    }

                }


            }
            
        }
        println!("squares count: {squares_count}")
    }

}
// for each array in the 2darray
    // for each value in the array
        // if value is "." skip value
        // elif value is "#":
            // for each value in the array after index of value
                // if value is "." skip value
                // elif value is "#":
                // find squarelength as diff between index of value1 and value2
                // is there a "#" if you add squarelength 
                // to the array's index to find lower rows and compare their value1 and value2
                // if value1, value2, value3, value4 all have a "#" 
                    // then number_of_squares count goes up +1 





// let contents = fs::read_to_string("input.txt")
// .expect("Failedto read file");
// for each line in the contents, 
// create a vector where it asigns each character in the line 
// to a new index in the vector


// 
// #.#.#
// .....
// #.#.#
// .....
// #.#.#

// let v1 = vec![a,b,c,d,e]
// a = ["#", ".", "#", ".", "#"]
// b =["#", ".", "#", ".", "#"]
// c =["#", ".", "#", ".", "#"]
// d =["#", ".", "#", ".", "#"]
// e =["#", ".", "#", ".", "#"]


// for each array in the 2darray
    // for each value in the array
        // if value is "." skip value
        // elif value is "#":
            // for each value in the array after index of value
                // if value is "." skip value
                // elif value is "#":
                // find squarelength as diff between index of value1 and value2
                // is there a "#" if you add squarelength 
                // to the array's index to find lower rows and compare their value1 and value2
                // if value1, value2, value3, value4 all have a "#" 
                    // then number_of_squares count goes up +1 