use std::env;
use std::process;

mod hash_functions;
mod cli;
mod utils;

use hash_functions::{sha256, blake2b, sha3};
use cli::{parse_args, print_help};
use utils::{read_input, display_results};

fn run_hash_function(algorithm: &str, input: &str) {
    let result = match algorithm {
        "sha256" => sha256(input),
        "blake2b" => blake2b(input),
        "sha3" => sha3(input),
        _ => {
            eprintln!("Unknown algorithm: {}", algorithm);
            process::exit(1);
        }
    };

    display_results(algorithm, input, &result);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let (algorithm, input_option) = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(_) => {
            eprintln!("Invalid arguments. For more information, use --help.");
            print_help();
            process::exit(1);
        }
    };

    // Read input and handle interactive mode
    let input = match input_option {
        Some(input) => input,
        None => {
            println!("Enter the input text:");
            loop {
                let user_input = read_input();
                if user_input.trim().is_empty() {
                    println!("Input cannot be empty. Please enter a valid input:");
                    continue;
                } else {
                    return run_hash_function(&algorithm, &user_input);
                }
            }
        }
    };

    // Run the selected hash function
    run_hash_function(&algorithm, &input);
}