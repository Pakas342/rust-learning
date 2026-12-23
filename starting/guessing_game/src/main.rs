use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let number_to_guess = rand::rng().random_range(1..=100);

    println!("please input your guess");

    loop {
        // this has to be inside the loop, otherwise the line stdin read appends
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read line");

        // I don't add \n after guess, because it is capturing the \n of the end of line
        println!("You guessed: {guess}The number was: {number_to_guess}");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please input a valid number");
                continue;
            }
        };

        match guess.cmp(&number_to_guess) {
            Ordering::Less => println!("Too small! try again"),
            Ordering::Equal => {
                println!("Correct!");
                break;
            }
            Ordering::Greater => println!("Too big! try again"),
        }
    }
}
