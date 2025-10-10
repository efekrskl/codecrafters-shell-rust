use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub enum ShellCommand {
    Exit,
    Echo,
    Type,
    Pwd,
    Cd,
    History,
    Unknown,
}

pub type ShellResult<T> = Result<T, Box<dyn std::error::Error>>;

impl FromStr for ShellCommand {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "exit" => Ok(ShellCommand::Exit),
            "echo" => Ok(ShellCommand::Echo),
            "type" => Ok(ShellCommand::Type),
            "cd" => Ok(ShellCommand::Cd),
            "pwd" => Ok(ShellCommand::Pwd),
            "history" => Ok(ShellCommand::History),
            _ => Ok(ShellCommand::Unknown),
        }
    }
}
