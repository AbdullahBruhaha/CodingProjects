fn main() {
    let x: i32= 4;
    println!("main x is: {x}");
    another_function(5);
    println!("The value of at end x is: {x}");

}

fn another_function(x: i32) {
    println!("The value of x is: {x}");
}