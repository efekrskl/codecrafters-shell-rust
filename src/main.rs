mod command;
mod exec;
mod parse;
mod shell_io;
mod types;

use std::io::{self, Write};
use types::ShellResult;
use crate::command::ParsedCommand;

fn main() -> ShellResult<()> {
    loop {
        print!("$ ");
        io::stdout().flush()?;

        let mut input = String::new();

        io::stdin().read_line(&mut input)?;

        match ParsedCommand::from_input(&input)? {
            Some(cmd) => {
                if let Err(err) = cmd.execute() {
                    eprintln!("Error: {err}");
                }
            }
            None => {
                continue;
            }
        }
    }
}
