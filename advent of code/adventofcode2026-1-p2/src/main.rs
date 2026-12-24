use std::fs;
use std::collections::HashMap;

fn main() {
    let contents = fs::read_to_string("input.txt")
    .expect("Failedto read file");
    
    let mut contents_map = HashMap::new();
    
    for line in contents.lines() {
        let number: u32 = line.trim().parse()
            .expect("Failed to read line");
        *contents_map.entry(number).or_insert(0) += 1;
    
    }
    
    // (number, frequeny)
    let mut sorted_contents: Vec<(u32, u32)> = contents_map.into_iter().collect();

    sorted_contents.sort_by(|a, b| a.1.cmp(&b.1));
    
    let results:i32 = sorted_contents.iter().take(3).map(|(n, _)| *n as i32).product();
    
    println!("Result: {results}");
    
}


// bla bla allow rust to read inputs with use std::fs
// assign contents of file to a immutable variable

// also need to probably split the contents variable into a hashmap which is probs easy 

// make variables for highest used numbers, and just go through the list and assign it to top 3 as you go along
// which is probs easier and less resource intensive

// and then top 3 * top 2 * top 1 highest used numbers get multiplied together and print out answer  