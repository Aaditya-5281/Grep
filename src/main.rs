use clap::Parser;
use grrs::{find_matches, print_matches};

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli {
    /// The pattern to look for
    pattern: String,
    /// The path to the file to read
    path: std::path::PathBuf,
}

fn main() {
    let args = Cli::parse();
    
    if let Err(e) = print_matches(&args.pattern, &args.path) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

#[test]
fn find_content_in_file() -> Result<(), Box<dyn std::error::Error>> {
    let file = assert_fs::NamedTempFile::new("sample.txt")?;
    file.write_str("A test\nActual content\nMore content\nAnother test")?;

    let mut cmd = assert_cmd::Command::cargo_bin("grrs")?;
    cmd.arg("test").arg(file.path());
    cmd.assert()
        .stdout(predicates::str::contains("A test\nAnother test"));
    Ok(())
}

