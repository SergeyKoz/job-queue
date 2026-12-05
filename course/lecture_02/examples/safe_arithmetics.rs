fn main() {
    let value: u8 = 255;
    let value = value.saturating_add(100);
    println!("{}", value);
}
