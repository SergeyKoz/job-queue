// rustc --edition 2024 private_field.rs
mod domain {
    pub struct Priority(u8);

    impl Priority {
        pub fn new(value: u8) -> Result<Priority, String> {
            if value <= 10 {
                Ok(Priority(value))
            } else {
                Err(format!("priority {value} is out of range 0..=10"))
            }
        }
    }
}

fn main() {
    let mut priority = domain::Priority::new(3).unwrap();
    priority.0 = 11; // E0616: the field is private to the domain module.
}
