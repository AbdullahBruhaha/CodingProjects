

use std::fs;


fn main() {
    let contents = fs::read_to_string("input.txt")
    .expect("Failedto read file");
    
    let waypoints_map = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut waypoint_frequency = [0; 6];
    

    let mut distance_travelled: usize = 0;
    let mut starting_pointer: usize = 0;

    for waypoint in contents.trim().chars() {

        let index: usize = waypoints_map.iter().position(|&x| x == waypoint).unwrap();
        waypoint_frequency[index] += 1;

    }

    let mut reordered_input = String::new(); 
    
    for _ in 0..waypoint_frequency[0] {
        reordered_input.push(waypoints_map[0]);
    }
    for i in (1..waypoint_frequency.len()).rev() {
        for _ in 0..waypoint_frequency[i] {
            reordered_input.push(waypoints_map[i]);
        }
    }

    
    println!("Reordered input: {reordered_input}");



    for reordered_waypoint in reordered_input.trim().chars() {

        match waypoints_map.iter().position(|&x| x == reordered_waypoint) {
            Some(index) => {
                let distance_to_destination;
                if index > starting_pointer {
                    distance_to_destination = index - starting_pointer;
                } else {
                    distance_to_destination = waypoints_map.len() - starting_pointer + index;
                }

            distance_travelled += distance_to_destination;
            starting_pointer = index;
            

            },
            None => {
                println!("Letter not found in waypoints_map");
            }

        }
    }
    println!("Total distance travelled: {distance_travelled}");
}


// create list of waypoints based on: r, o, y, g, b, v
                    //   pointers:    0, 1, 2, 3, 4, 5
// pointer position = distance from start

// starting position should be assigned to be the pointer of the first letter in the input file, and start counting distance from there. 
// that also means we need to make sure it starts counting distance from the second letter

// just loop through input file per letter, and query the list for the distance travelled to get to the next letter

// due to the list being circular, 
// if the destination pointer is greater than the starting pointer, 
// then the distance is just the difference between the two pointers.

// and if the destination of the pointer is less or equal to the starting pointer,
// then the distance is the length of the list - starting pointer + destination pointer

// afterwards just need to save the distance travelled and add it each time to a total distance variable and then print at the end