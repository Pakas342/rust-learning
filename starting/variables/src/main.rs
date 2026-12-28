const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    println!("Three hours in seconds {THREE_HOURS_IN_SECONDS}");

    let x = 5;
    println!("shadowed x {x}");

    let y = &x;
    println!("y saved as &x (reference to x?) {y}"); // wrong, rust auto dereference.
    println!("y saved as &x (reference to x!) {:p}", y); // wrong, rust auto dereference.

    let x = x + 1;
    println!("after shadowing again {x}");
    {
        let x = x * 2;
        println!("after shadowing inner x {x}");
        println!("The value of x in the inner scope is: {x}");
    }
}
