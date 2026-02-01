use rand::Rng;
use std::{cmp::Ordering, io};

fn generate_random_number() -> i32 {
    let mut rng = rand::thread_rng();
    let random_number = rng.gen_range(1..=10);
    return random_number;
}

fn print_separator() {
    println!("---------------------------------------");
}

fn main() {
    println!("Welcome to guessing game!");
    print_separator();

    let mut number_of_games = String::new();

    println!("How many games do you want to play? Default is 1.");

    io::stdin()
        .read_line(&mut number_of_games)
        .expect("Err reading number of games..");

    let number_of_games = number_of_games.trim().parse();

    let mut game_counts: i32 = 1;

    match number_of_games {
        Ok(number) => {
            game_counts = number;
        }
        Err(_e) => {
            println!("Defaulting to 1 game.");
        }
    };

    let mut levels: Vec<i32> = Vec::new();

    for _ in 0..game_counts {
        levels.push(generate_random_number());
    }

    let mut game_round = 0;
    let mut wins = 0;
    let mut loses = 0;
    let mut wins_on_first_try = 0;

    while game_round < game_counts {
        print_separator();

        println!("Let's begin\nRound {}", game_round + 1);
        println!("Can you guess the number I'm thinking of?");
        println!("It is between 1 and 10. You get three tries to guess.");
        println!("Good luck!");

        print_separator();

        let mut tries = 3;
        let random_number = levels[game_round as usize];

        println!("I got the number, what's your guess?");

        while tries > 0 {
            let mut user_guess = String::new();

            io::stdin()
                .read_line(&mut user_guess)
                .expect("Err reading user guess..");

            let user_guess = user_guess.trim().parse();

            let user_guess: i32 = match user_guess {
                Ok(number) => number,
                Err(_e) => {
                    println!("Uh, you have to enter a number..");
                    continue;
                }
            };

            match user_guess.cmp(&random_number) {
                Ordering::Greater => {
                    println!("You guessed higher..");
                }
                Ordering::Less => {
                    println!("You guessed lower..");
                }
                Ordering::Equal => {
                    println!("Bingo! It was indeed {user_guess}");
                    wins += 1;

                    if tries == 3 {
                        println!("Getting on first try is crazy btw!");
                        wins_on_first_try += 1;
                    }
                }
            }

            tries -= 1;

            println!("You have {tries} tries left.");

            print_separator();
        }

        game_round += 1;

        if tries == 0 {
            println!("It was {random_number}, better luck next time!");
            loses += 1;

            print_separator();
        }
    }

    print_separator();
    print_separator();

    println!("Had fun playing?");
    println!("You won {wins} times and lost {loses} times.");

    if wins_on_first_try > 2 {
        println!("That too, got {wins_on_first_try} correct on first try!");
    }

    print_separator();
}
