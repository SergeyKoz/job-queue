// rustc --edition 2024 missing_from.rs
use std::num::ParseIntError;

#[allow(dead_code)]
#[derive(Debug)]
enum ImportError {
    NotANumber(ParseIntError),
}

// E0277: the question mark needs From<ParseIntError> for ImportError.

fn read_priority(text: &str) -> Result<u8, ImportError> {
    let value = text.trim().parse::<u8>()?;
    Ok(value)
}

fn main() {
    println!("{:?}", read_priority("3"));
}
