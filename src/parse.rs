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

// todo: maybe convert this to have double state split_unquoted_pipe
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
    Pipeline(ParsedCommand, ParsedCommand),
}

pub fn parse_line(input: &str) -> ShellResult<Option<ParsedLine>> {
    if let Some((left, right)) = split_unquoted_pipe(input) {
        let Some(left_cmd) = ParsedCommand::from_input(&left)? else {
            return Ok(None);
        };
        let Some(right_cmd) = ParsedCommand::from_input(&right)? else {
            return Ok(None);
        };

        Ok(Some(ParsedLine::Pipeline(left_cmd, right_cmd)))
    } else {
        let Some(cmd) = ParsedCommand::from_input(input)? else {
            return Ok(None);
        };

        Ok(Some(ParsedLine::Single(cmd)))
    }
}

pub fn split_unquoted_pipe(input: &str) -> Option<(String, String)> {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;

    for (i, ch) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }

        match ch {
            '\\' if !in_single => {
                escaped = true;
            }
            '\'' if !in_double => {
                in_single = !in_single;
            }
            '"' if !in_single => {
                in_double = !in_double;
            }
            '|' if !in_single && !in_double => {
                let (left, right_with_pipe) = input.split_at(i);

                let right = &right_with_pipe[1..];

                return Some((left.trim().to_string(), right.trim().to_string()));
            }
            _ => {}
        }
    }

    None
}
