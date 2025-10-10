mod command;
mod exec;
mod helper;
mod parse;
mod shell_io;
mod types;

use std::env;
use std::path::Path;
use rustyline::config::Configurer;
use crate::exec::{execute_multi_pipeline};
use crate::helper::CommandHelper;
use crate::parse::{parse_multi_pipes, ParsedLine};
use rustyline::history::{FileHistory, History};
use rustyline::Editor;
use types::ShellResult;

fn main() -> ShellResult<()> {
    let mut readline = Editor::<CommandHelper, FileHistory>::new().unwrap();
    readline.set_helper(Some(CommandHelper::new()));
    readline.set_auto_add_history(true);
    readline.set_history_ignore_dups(false)?;

    if let Some(history_file) = env::var("HISTFILE").ok() {
        let path = Path::new(&history_file);
        readline.history_mut().load(path)?;
    }

    loop {
        let line = readline.readline("$ ");

        match line {
            Ok(input) => {
                match parse_multi_pipes(&input)? {
                    Some(ParsedLine::MultiPipeline(pipes)) => {
                        execute_multi_pipeline(pipes)?;
                    }
                    Some(ParsedLine::Single(cmd)) => cmd.execute(Some(readline.history_mut()))?,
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
