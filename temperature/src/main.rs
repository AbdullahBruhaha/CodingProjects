use std::io;

fn main() {
    println!("Input which temperature you want to convert from: Fahrenheit(F) or Celsius(C)");

    let temp_type = loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().to_uppercase().as_str() {
            "F" | "FAHRENHEIT" => break "F".to_string(),
            "C" | "CELSIUS" => break "C".to_string(),
            _ => {
                println!("Please enter F or C");
                continue;
            }
        };
    };

    println!("Input the temperature in {temp_type}");

    let temp_value = loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<i32>() {
            Ok(num) => break num,
            _ => {
                println!("Please enter a valid number");
                continue;
            }
        };
    };

    if temp_type == "C" {
        let fahr = (temp_value * 9 / 5) + 32;
        println!("{temp_value}C converted to Fahrenheit is: {fahr}F");
    } else {
        let celc = (temp_value - 32) * 5 / 9;
        println!("{temp_value}F converted to Celsius is: {celc}C");
    }
}