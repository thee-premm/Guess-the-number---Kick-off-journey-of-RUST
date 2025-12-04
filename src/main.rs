use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number");

    // generating random number between 1 to 100
    let secert_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Enter your guess");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to get the input");

        // parsing into u32 from string
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter valid input");
                continue;
            }
        };

        println!("Your guess is {guess}");

        // now the guessing part comes here
        match guess.cmp(&secert_number) {
            Ordering::Equal => {
                println!("\nYou won !");
                println!("The seceret number was {secert_number}");
                println!("Thank you ❤️");
                break;
            }
            Ordering::Greater => println!("Too big..."),
            Ordering::Less => println!("Too small..."),
        }
    }
}
