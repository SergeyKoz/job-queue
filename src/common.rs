use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub enum Command {
    Preview,
}

impl FromStr for Command {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "preview" => Ok(Command::Preview),
            _ => Err(format!("Unknown command: {}", input)),
        }
    }
}
