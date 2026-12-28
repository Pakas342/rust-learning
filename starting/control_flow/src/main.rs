fn main() {
    let number = 10;

    if number % 4 == 0 {
        println!("number divisible by 4");
    } else if number % 3 == 0 {
        println!("number divisible by 3");
    } else if number % 2 == 0 {
        println!("number's even");
    } else {
        println!("number's not even");
    }

    // there's also match, but they aren't teaching me that yet

    // also usable on an let statement
    // both must be of the same type
    let number_2 = if number % 2 == 0 { 0 } else { 1 };
    // if different types, compiler wll complain
    // let number_2 = if number % 2 == 0 { 10 } else { 'i' };

    let mut counter = number_2;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("the result should be 20 {result}")
}
