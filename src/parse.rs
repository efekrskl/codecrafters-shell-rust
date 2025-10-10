use crate::command::ParsedCommand;
use crate::shell_io::Redirs;
use crate::types::ShellResult;

#[derive(PartialEq)]
pub enum QuoteState {
    NoQuote,
    InSingleQuote,
    InDoubleQuote,
}

#[derive(Debug)]
pub enum OutputTarget {
    Stdout,
    NewFile(String),
    AppendFile(String),
}

pub fn parse_args(input: &str) -> Vec<String> {
    use QuoteState::*;

    let mut chars = input.chars().peekable();
    let mut args: Vec<String> = Vec::new();
    let mut current_arg = String::new();
    let mut current_state = NoQuote;

    while let Some(c) = chars.next() {
        if c == '\\' && current_state == NoQuote {
            match chars.next() {
                Some('\n') => { /* line continuation: skip both */ }
                Some(next) => current_arg.push(next),
                None => current_arg.push('\\'),
            }
            continue;
        }

        if c == '\\' && current_state == InSingleQuote {
            current_arg.push('\\');
            continue;
        }

        if c == '\\' && current_state == InDoubleQuote {
            match chars.peek() {
                Some(&next_c @ ('"' | '\\' | '$' | '`')) => {
                    chars.next();
                    current_arg.push(next_c);
                }
                Some(&'\n') => {
                    chars.next();
                }
                Some(&other) => {
                    current_arg.push('\\');
                    current_arg.push(other);
                    chars.next();
                }
                None => current_arg.push('\\'),
            }

            continue;
        }

        match (c, &current_state) {
            ('"', NoQuote) => {
                current_state = InDoubleQuote;
                continue;
            }
            ('"', InDoubleQuote) => {
                current_state = NoQuote;
                continue;
            }
            ('\'', NoQuote) => {
                current_state = InSingleQuote;
                continue;
            }
            ('\'', InSingleQuote) => {
                current_state = NoQuote;
                continue;
            }
            _ => {}
        }

        if c.is_whitespace() && current_state == NoQuote {
            if !current_arg.is_empty() {
                args.push(current_arg.clone().trim().to_string());
                current_arg.clear();
            }
            continue;
        }

        current_arg.push(c);
    }

    if !current_arg.is_empty() {
        let s = std::mem::take(&mut current_arg);
        args.push(s.trim().to_string())
    }

    args
}

pub fn parse_target(mut tokens: Vec<String>) -> (Vec<String>, Redirs) {
    let mut i = 0;
    let mut out = OutputTarget::Stdout;
    let mut err = OutputTarget::Stdout;

    while i < tokens.len() {
        match tokens[i].as_str() {
            ">" | "1>" | "2>" | "1>>" | ">>" | "2>>" => {
                if i + 1 < tokens.len() {
                    let path = tokens.remove(i + 1);
                    match tokens[i].as_str() {
                        "1>>" | ">>" => out = OutputTarget::AppendFile(path),
                        "2>>" => err = OutputTarget::AppendFile(path),
                        "2>" => err = OutputTarget::NewFile(path),
                        _ => out = OutputTarget::NewFile(path),
                    }
                    tokens.remove(i);

                    continue;
                } else {
                    tokens.remove(i);
                    continue;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    (tokens, Redirs { out, err })
}

pub enum ParsedLine {
    Single(ParsedCommand),
    MultiPipeline(Vec<ParsedCommand>),
}


pub fn parse_multi_pipes(input: &str) -> ShellResult<Option<ParsedLine>> {
    let pipes = split_multiple_pipes(input);

    if pipes.len() == 1 {
        let Some(cmd) = ParsedCommand::from_input(input)? else {
            return Ok(None);
        };

        Ok(Some(ParsedLine::Single(cmd)))
    } else {
        let cmds = pipes
            .iter()
            .map(|pipe| ParsedCommand::from_input(pipe)?.ok_or_else(|| "Unknown command".into()))
            .collect::<Result<Vec<ParsedCommand>, Box<dyn std::error::Error>>>()?;

        Ok(Some(ParsedLine::MultiPipeline(cmds)))
    }
}

pub fn split_multiple_pipes(input: &str) -> Vec<String> {
    use QuoteState::*;

    let mut chars = input.chars().peekable();
    let mut pipes: Vec<String> = Vec::new();
    let mut current_pipe = String::new();
    let mut current_state = NoQuote;

    while let Some(c) = chars.next() {
        match (c, &current_state) {
            ('\'', NoQuote) => {
                current_state = InSingleQuote;
                current_pipe.push(c);
                continue;
            }
            ('\'', InSingleQuote) => {
                current_state = NoQuote;
                current_pipe.push(c);
                continue;
            }
            ('"', NoQuote) => {
                current_state = InDoubleQuote;
                current_pipe.push(c);
                continue;
            }
            ('"', InDoubleQuote) => {
                current_state = NoQuote;
                current_pipe.push(c);
                continue;
            }
            ('|', NoQuote) => {
                // todo: can we remove clone()?
                pipes.push(current_pipe.trim().to_string());
                current_pipe.clear();

                continue;
            }
            _ => {
                current_pipe.push(c);
                continue;
            }
        }
    }

    if !current_pipe.is_empty() {
        pipes.push(current_pipe.trim().to_string());
    }

    pipes
}
