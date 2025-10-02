use crate::exec::{execute_path, which};
use crate::parse::{parse_args, parse_target};
use crate::shell_io::{Redirs, ShellIo};
use crate::types::{ShellCommand, ShellResult};
use std::{env, process};

pub struct ParsedCommand {
    pub command: String,
    pub args: Vec<String>,
    redirs: Redirs,
}

impl ParsedCommand {
    pub fn from_input(input: &str) -> ShellResult<Option<Self>> {
        let parts = parse_args(&input);
        if parts.is_empty() {
            return Ok(None);
        }

        let (command, args_raw) = parts.split_first().unwrap();
        let (args, redirs) = parse_target(args_raw.to_vec());

        Ok(Some(Self {
            command: command.clone(),
            args,
            redirs,
        }))
    }
}

impl ParsedCommand {
    pub fn execute(&self) -> ShellResult<()> {
        let shell_cmd = self
            .command
            .parse::<ShellCommand>()
            .unwrap_or(ShellCommand::Unknown);
        let mut io = ShellIo::from_redirs(&self.redirs)?;

        match shell_cmd {
            ShellCommand::Exit => self.handle_exit(&mut io)?,
            ShellCommand::Echo => self.handle_echo(&mut io)?,
            ShellCommand::Type => self.handle_type(&mut io)?,
            ShellCommand::Pwd => self.handle_pwd(&mut io)?,
            ShellCommand::Cd => self.handle_cd(&mut io)?,
            ShellCommand::Unknown => self.handle_external(&mut io)?,
        };

        Ok(())
    }

    fn handle_echo(&self, io: &mut ShellIo) -> ShellResult<()> {
        let args_str = self.args.join(" ");
        io.out_line(&args_str)?;

        Ok(())
    }

    fn handle_exit(&self, io: &mut ShellIo) -> ShellResult<()> {
        let Some(code) = self.args.get(0) else {
            process::exit(0);
        };

        let code = code.parse();

        match code {
            Ok(code) => {
                process::exit(code);
            }
            Err(_) => {
                io.err_line("Invalid integer.")?;
            }
        }

        Ok(())
    }

    fn handle_type(&self, io: &mut ShellIo) -> ShellResult<()> {
        let Some(executable_name) = self.args.get(0) else {
            return Ok(());
        };

        let executable_as_command = executable_name.parse::<ShellCommand>().unwrap();
        if executable_as_command != ShellCommand::Unknown {
            io.out_line(&format!("{} is a shell builtin", executable_name))?;
        } else {
            if let Some(found_path) = which(executable_name) {
                io.out_line(&format!(
                    "{executable_name} is {}",
                    found_path.to_string_lossy()
                ))?;
            } else {
                io.err_line(&format!("{}: not found", executable_name.trim()))?;
            }
        }

        Ok(())
    }

    fn handle_pwd(&self, io: &mut ShellIo) -> ShellResult<()> {
        let Ok(path) = env::current_dir() else {
            return Ok(());
        };

        io.out_line(&format!("{}", path.to_string_lossy()))?;

        Ok(())
    }

    fn handle_cd(&self, io: &mut ShellIo) -> ShellResult<()> {
        let Some(new_path) = self.args.get(0) else {
            return Ok(());
        };

        let target = if *new_path == "~" {
            env::var("HOME")?
        } else {
            new_path.to_string()
        };

        if let Err(_) = env::set_current_dir(target) {
            io.err_line(&format!("cd: {new_path}: No such file or directory"))?;
        };

        Ok(())
    }

    fn handle_external(&self, io: &mut ShellIo) -> ShellResult<()> {
        if let Some(_) = which(&self.command) {
            match execute_path(&self.command, &self.args) {
                Ok((stdout, stderr)) => {
                    io.out_raw(&stdout)?;
                    io.err_raw(&stderr)?;
                }
                Err(err) => {
                    io.err_line(&format!("{}: {}", &self.command, err))?;
                }
            }
        } else {
            io.err_line(&format!("{}: command not found", self.command))?;
        }

        Ok(())
    }
}
