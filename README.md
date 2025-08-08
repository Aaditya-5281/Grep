# Grep 

A simple grep-like tool written in Rust for searching patterns in files.

## Description

`Grep` is a command-line tool that searches for a specified pattern within a file and displays all lines that contain that pattern. It's inspired by the Unix `grep` command and serves as a learning project for Rust development.

## Features

- Search for text patterns in files
- Simple and fast command-line interface
- Error handling for file operations
- Comprehensive test coverage

## Installation

### Prerequisites

- Rust (latest stable version)
- Cargo (comes with Rust)

### Building from Source

1. Clone the repository:
```bash
git clone <repository-url>
cd grrs
```

2. Build the project:
```bash
cargo build --release
```

3. The binary will be available at `target/release/grrs`

## Usage

```bash
grrs <pattern> <file_path>
```

### Arguments

- `pattern`: The text pattern to search for in the file
- `file_path`: The path to the file to search in

### Examples

Search for the word "hello" in a file:
```bash
grrs hello example.txt
```

Search for a phrase:
```bash
grrs "hello world" example.txt
```

## Development

### Running Tests

```bash
cargo test
```

### Running the Application

```bash
cargo run <pattern> <file_path>
```

Example:
```bash
cargo run test sample.txt
```

## Project Structure

```
grrs/
├── Cargo.toml          # Project configuration and dependencies
├── src/
│   ├── lib.rs          # Library crate with core search functionality
│   └── main.rs         # Binary crate that uses the library
└── README.md           # This file
```

## Library Usage

The project provides a library crate that can be used in other Rust projects:

```rust
use grrs::{find_matches, print_matches};

// Search and return matching lines
let matches = find_matches("hello", "example.txt").unwrap();
for line in matches {
    println!("{}", line);
}

// Search and print matching lines directly
print_matches("hello", "example.txt").unwrap();
```

## Dependencies

### Runtime Dependencies
- `clap`: Command-line argument parsing

### Development Dependencies
- `assert_cmd`: Testing command-line applications
- `assert_fs`: Testing file system operations
- `predicates`: Testing predicates for assertions
- `tempfile`: Temporary file creation for tests

## Testing

The project includes a test that verifies the search functionality:

- `find_content_in_file()`: Tests that the tool correctly finds and displays lines containing the specified pattern

## Error Handling

The application handles various error scenarios:
- File not found or unreadable
- Line reading errors
- Invalid command-line arguments

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Run the test suite
6. Submit a pull request

## License

This project is open source. Please check the repository for license information.

## Acknowledgments

This project is inspired by the Unix `grep` command and serves as a practical example of Rust development with command-line interfaces.
