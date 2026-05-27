use std::error::Error;

/// Prints the help message for the CLI tool.
pub fn print_help() {
    println!("Cryptography Hash Analyzer\n");
    println!("Usage:");
    println!("  hash-analyzer <algorithm> [input]\n");
    println!("\n");
    println!("Options:");
    println!("  algorithm    The hash algorithm to use (sha256, blake2b, sha3)\n");
    println!("  input        The input string to hash (optional, will prompt if omitted)\n");
    println!("\n");
    println!("Examples:");
    println!("  hash-analyzer sha256 'hello world'\n");
    println!("  hash-analyzer blake2b\n");
    println!("  hash-analyzer sha3 'another example'\n");
    println!("\n");
    println!("Interactive Mode\n");
    println!("If no input is provided, the tool will prompt you to enter it interactively.\n");
}

/// Parses command-line arguments and returns the selected algorithm and optional input.
/// # Arguments
/// * `args` - A slice containing the command-line arguments.
/// # Returns
/// On success, returns a tuple of the selected algorithm and an optional input string.
/// On failure, returns an error with a description of the issue.
/// # Errors
/// Returns an error if the arguments are invalid or if the algorithm is unsupported.
pub fn parse_args(args: &[String]) -> Result<(String, Option<String>), Box<dyn Error>> {
    if args.len() < 2 {
        return Err("Not enough arguments provided. Use --help for usage information.".into());
    }
    
    let algorithm = match args[1].to_lowercase().as_str() {
        "sha256" | "blake2b" | "sha3" => args[1].to_string(),
        _ => return Err("Unsupported algorithm. Use --help for a list of supported algorithms.".into()),
    };
    
    let input = if args.len() > 2 {
        Some(args[2..].join(" "))
    } else {
        None
    };

    Ok((algorithm, input))
}