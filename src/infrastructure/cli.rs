use crate::infrastructure::errors::CliError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub enum Command {
    Preview,
    Find,
    Run,
}

impl FromStr for Command {
    type Err = CliError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "preview" => Ok(Command::Preview),
            "find" => Ok(Command::Find),
            "run" => Ok(Command::Run),
            _ => Err(CliError::UnknownCommand(input.to_string())),
        }
    }
}

pub fn define_param(param: usize) -> Result<String, CliError> {
    std::env::args()
        .nth(param)
        .ok_or(CliError::MissingArg(param))
}
