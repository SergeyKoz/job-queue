// rustc --edition 2024 question_in_unit.rs
fn main() {
    let text = std::fs::read_to_string("jobs_import_practice.csv")?; // E0277
    println!("{text}");
}
