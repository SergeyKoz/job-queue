use crate::infrastructure::errors::FileReadError;
use std::fs;

pub fn load_content(path: &str) -> Result<String, FileReadError> {
    fs::read_to_string(path).map_err(|source| FileReadError {
        path: path.to_string(),
        source,
    })
}
