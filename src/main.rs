mod command;
mod exec;
mod parse;
mod shell_io;
mod types;
mod helper;

use rustyline::history::FileHistory;
use rustyline::{Editor};
use types::ShellResult;
use crate::exec::execute_pipeline;
use crate::helper::CommandHelper;
use crate::parse::{parse_line, ParsedLine};

fn main() -> ShellResult<()> {
    let mut readline = Editor::<CommandHelper, FileHistory>::new().unwrap();
    readline.set_helper(Some(CommandHelper::new()));

    loop {
        let line = readline.readline("$ ");
        match line {
            Ok(input) => {
                match parse_line(&input)? {
                    Some(ParsedLine::Pipeline(left, right)) => {
                        execute_pipeline(&left, &right)?;
                    }
                    Some(ParsedLine::Single(cmd)) => { cmd.execute()? }
                    None => {}
                }
            },
            Err(rustyline::error::ReadlineError::Eof) => {
                break;
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("^C");
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }

    Ok(())
}
