use crate::infrastructure::errors::FileReadError;
use std::fs;

pub fn load_content(path: &str) -> Result<String, FileReadError> {
    fs::read_to_string(path).map_err(|source| FileReadError {
        path: path.to_string(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn load_content_missing_file() {
        let path = "definitely/not/existing/file.csv";
        let error = load_content(path).unwrap_err();

        assert_eq!(error.path, path);
        assert_eq!(error.source.kind(), ErrorKind::NotFound);
    }

    #[test]
    fn load_content_existing_file() {
        let content = load_content("Cargo.toml").unwrap();

        assert!(content.contains("[package]"));
    }
}
