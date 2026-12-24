use std::cmp::Ordering::*;
use std::io;

use rand::prelude::*;

fn main() {
    let num_to_guess = rand::rng().random_range(50..=100);

    loop {
        println!("Guess a number between 50 and 100");
        let mut num = String::new();
        // this is &mut num because in rust references are inmutable as
        // per they cannot change the value they reference to. For that, you have to make the reference
        // explicitly mutable
        io::stdin().read_line(&mut num).expect("Invalid line");

        let num: u32 = match num.trim().parse() {
            Ok(res) => {
                if res >= 50 && res <= 100 {
                    res
                } else {
                    continue;
                }
            }
            Err(_) => continue,
        };

        match num.cmp(&num_to_guess) {
            Greater => println!("Too big!"),
            Less => println!("Too small!"),
            Equal => {
                println!("Correct!");
                break;
            }
        }
    }
}
