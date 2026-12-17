// rustc --edition 2024 private_ctor.rs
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
    let _ok = domain::Priority::new(3);
    let _bad = domain::Priority(11); // E0603: the tuple constructor is private.
}
