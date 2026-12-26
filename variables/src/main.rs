const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    println!("Three hours in seconds {THREE_HOURS_IN_SECONDS}");

    let x = 5;

    let y = &x;
    println!("before shadowing {y}");

    let x = x + 1;
    let t = &x;
    println!("after shadowing {t}");
    {
        let x = x * 2;
        let u = &x;
        println!("after shadowing inner {u}");
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}
