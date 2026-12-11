use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub enum Command {
    Preview,
    Find,
    Run,
}

impl FromStr for Command {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "preview" => Ok(Command::Preview),
            "find" => Ok(Command::Find),
            "run" => Ok(Command::Run),
            _ => Err(format!("Unknown command: {}", input)),
        }
    }
}
