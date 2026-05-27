use std::io::{self, Write};

/// Reads input from the standard input and trims any trailing whitespace.
/// # Returns
/// A `String` containing the user's input.
pub fn read_input() -> String {
    let mut input = String::new();
    
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    
    input.trim().to_string()
}

/// Displays the results of the hash operation in a human-readable format.
/// # Arguments
/// * `algorithm` - The name of the hash algorithm used.
/// * `input` - The input string that was hashed.
/// * `result` - The resulting hash as a hexadecimal string.
pub fn display_results(algorithm: &str, input: &str, result: &str) {
    println!("\n=== Hash Analysis Results ===\n");
    println!("Algorithm : {}", algorithm);
    println!("Input     : {}", input);
    println!("Hash      : {}", result);
    println!("\n================================");
}