// A Result returned by main displays the I/O error using Debug.
use std::fs;
use std::io;

fn main() -> Result<(), io::Error> {
    let text = fs::read_to_string("missing/jobs_import_practice.csv")?;
    println!("{text}");
    Ok(())
}
