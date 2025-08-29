use thiserror::Error;

#[derive(Error, Debug)]
enum FileError {
    #[error("File '{0}' not found")]
    NotFound(String),
    #[error("File '{0}' is too large: {1} bytes")]
    TooLarge(String, u64),
}

fn check_file(filename: &str, size: u64) -> Result<String, FileError> {
    if filename.is_empty() {
        return Err(FileError::NotFound(filename.to_string()));
    }

    if size > 1000 {
        return Err(FileError::TooLarge(filename.to_string(), size));
    }

    Ok(format!("File {} is valid", filename))
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let result1 = check_file("", 500);
    println!("{}", result1.unwrap_err());

    let result2 = check_file("large.txt", 5000);
    println!("{}", result2.unwrap_err());

    let result3 = check_file("small.txt", 100);
    println!("{}", result3.unwrap());
}
