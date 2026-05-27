# Cryptography Hash Analyzer

The **Cryptography Hash Analyzer** is a Command-Line Interface (CLI) tool that allows users to analyze and compare the behavior of various cryptographic hash functions. This tool supports popular hash algorithms including SHA-256, Blake2b, and SHA-3, making it an essential utility for anyone interested in cryptography or data integrity checks.

## Features
- **Cryptographic Hashing**: Supports SHA-256, Blake2b, and SHA-3 hash functions.
- **Input Flexibility**: Accepts text input directly as a command-line argument or interactively via user input.
- **Real-Time Analysis**: Displays the hash output along with details such as the algorithm used and the input string.
- **Error Handling**: Provides informative error messages for unsupported hash functions or invalid input.

## How to Run

### Prerequisites
- [Rust](https://www.rust-lang.org/) (version 1.65.0 or higher)
- A terminal or command prompt

### Installation
1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/cryptography-hash-analyzer.git
   cd cryptography-hash-analyzer
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. Run the executable (located in `target/release/`):
   ```bash
   ./target/release/cryptography-hash-analyzer
   ```

Alternatively, build and run the project directly:
```bash
cargo run -- <algorithm> [input]
```

### Usage

#### Command Syntax
```
hash-analyzer <algorithm> [input]
```

- **`<algorithm>`**: The hash function to use. Choose from:
  - `sha256`
  - `blake2b`
  - `sha3`
- **`[input]`**: (Optional) The input string to hash. If omitted, the tool will prompt you to enter the input interactively.

#### Examples
- Hash a string with SHA-256:
  ```bash
  hash-analyzer sha256 "hello world"
  ```

- Hash a string with Blake2b:
  ```bash
  hash-analyzer blake2b "example input"
  ```

- Use SHA-3 without providing input (you will be prompted to type your input):
  ```bash
  hash-analyzer sha3
  ```

#### Help Menu
To view the help menu, run:
```bash
hash-analyzer --help
```

## Key Functionality
The Cryptography Hash Analyzer has the following core functionality:

1. **SHA-256 Hashing**:
   - Computes the 256-bit hash using the SHA-256 algorithm.
   - Utilizes the `sha2` crate for efficient and secure hashing.

2. **Blake2b Hashing**:
   - Implements the Blake2b cryptographic hash function.
   - Uses the `blake2` crate for hashing operations.

3. **SHA-3 Hashing**:
   - Generates a 256-bit hash using the SHA-3 algorithm.
   - Powered by the `sha3` crate for cryptographic operations.

4. **Command-Line Interface**:
   - Easy-to-use interface for selecting algorithms and providing inputs.
   - Displays error messages for invalid inputs or unsupported algorithms.

5. **Utilities**:
   - Interactive standard input when no input is provided as an argument.
   - Clear and formatted output for hash results.

## Demonstration
For a visual preview of the tool in action, open the `index.html` file in a web browser. The showcase simulates typical command-line usage and demonstrates the output format.

### Example Showcase
![Hash Analyzer Demo](images/demo.gif)

## What It Demonstrates
The Cryptography Hash Analyzer showcases:

1. **Cryptographic Hash Functions**: Highlights the differences among popular cryptographic hash functions, allowing users to understand their use cases.

2. **Performance Awareness**: By running different hash functions, users can observe varying performances based on the algorithm and input size.

3. **Command-Line Interfacing**: Demonstrates how to create a user-friendly and intuitive CLI tool using Rust.

4. **Software Testing**: Includes comprehensive unit tests to ensure the correctness of implementations and validate edge cases.

## Contribution
We welcome contributions to improve the tool, add new hash algorithms, or enhance functionality! Feel free to fork the repository and submit a pull request.

## License
This project is licensed under the **MIT License**. See the `LICENSE` file for more details.

---

Explore, analyze, and understand cryptographic hash functions with ease using the Cryptography Hash Analyzer. Happy hashing!