// This program intentionally panics on an invalid priority.
fn main() {
    let input = "high";
    let priority: u8 = input.parse().unwrap();
    println!("priority {priority}");
}
