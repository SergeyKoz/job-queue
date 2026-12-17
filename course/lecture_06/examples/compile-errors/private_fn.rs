// rustc --edition 2024 private_fn.rs
mod domain {
    pub fn create(kind: &str) -> String {
        validate(kind);
        kind.to_string()
    }

    fn validate(kind: &str) {
        assert!(!kind.is_empty());
    }
}

fn main() {
    let kind = domain::create("email_send");
    domain::validate(&kind); // E0603: validate is private to domain.
}
