fn main() {
    println!("Hello, world!");

    another_function(five(), letter_i());
}

fn another_function(x: i32, y: char) {
    println!("Another function. x is {x}, y is {y}");
}

fn five() -> i32 {
    5 // can also be return 5;
}
fn letter_i() -> char {
    return 'i'; // can also be 'i' no ;
}

// The reason is that ; marks the end of a statement, while leaving it with no ; it's like just
// returning that
