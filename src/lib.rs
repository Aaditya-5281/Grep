use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Search for a pattern in a file and return the lines that contain it.
/// 
/// # Arguments
/// 
/// * `pattern` - The pattern to search for
/// * `path` - The path to the file to search in
/// 
/// # Returns
/// 
/// Returns a `Result<Vec<String>, Box<dyn std::error::Error>>` where:
/// - `Ok(lines)` contains the lines that match the pattern
/// - `Err(e)` contains an error if the file cannot be read
/// 
/// # Examples
/// 
/// ```
/// use grrs::find_matches;
/// 
/// let matches = find_matches("hello", "example.txt").unwrap();
/// for line in matches {
///     println!("{}", line);
/// }
/// ```
pub fn find_matches(pattern: &str, path: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut matches = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if line.contains(pattern) {
            matches.push(line);
        }
    }

    Ok(matches)
}

/// Search for a pattern in a file and print the lines that contain it.
/// 
/// This function is similar to `find_matches` but prints the results directly
/// to stdout instead of returning them.
/// 
/// # Arguments
/// 
/// * `pattern` - The pattern to search for
/// * `path` - The path to the file to search in
/// 
/// # Returns
/// 
/// Returns a `Result<(), Box<dyn std::error::Error>>` where:
/// - `Ok(())` indicates success
/// - `Err(e)` contains an error if the file cannot be read
pub fn print_matches(pattern: &str, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let matches = find_matches(pattern, path)?;
    
    for line in matches {
        println!("{}", line);
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_find_matches() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "A test\nActual content\nMore content\nAnother test").unwrap();
        
        let matches = find_matches("test", temp_file.path()).unwrap();
        assert_eq!(matches, vec!["A test", "Another test"]);
    }

    #[test]
    fn test_find_matches_no_matches() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "Actual content\nMore content").unwrap();
        
        let matches = find_matches("nonexistent", temp_file.path()).unwrap();
        assert_eq!(matches, Vec::<String>::new());
    }

    #[test]
    fn test_find_matches_file_not_found() {
        let result = find_matches("test", Path::new("nonexistent.txt"));
        assert!(result.is_err());
    }
}
