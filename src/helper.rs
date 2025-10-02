use crate::exec::find_path_executables;
use crate::shell_io::ShellIo;
use rustyline::completion::{Completer, FilenameCompleter, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::Helper;
use std::cell::RefCell;

pub struct CommandHelper {
    commands: Vec<String>,
    file_completer: FilenameCompleter,
    last_frag: RefCell<Option<String>>,
}

// todo: unify commands?
impl CommandHelper {
    pub fn new() -> Self {
        Self {
            commands: vec!["exit".to_string(), "echo".to_string()],
            file_completer: FilenameCompleter::new(),
            last_frag: RefCell::new(None),
        }
    }
}

impl Validator for CommandHelper {}

impl Highlighter for CommandHelper {}

impl Hinter for CommandHelper {
    type Hint = String;
}

impl Helper for CommandHelper {}

impl Completer for CommandHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let start = line[..pos]
            .rfind(char::is_whitespace)
            .map(|i| i + 1)
            .unwrap_or(0);
        let frag = &line[start..pos];

        if frag.len() < 2 {
            return Ok((start, Vec::new()));
        }

        // Look for executables in work dir
        let (fstart, mut fitems) = self.file_completer.complete(line, pos, ctx)?;
        if frag.starts_with('~')
            || frag.starts_with("./")
            || frag.starts_with("../")
            || frag.starts_with('/')
            || frag.contains('/')
        {
            for p in &mut fitems {
                p.replacement = format!("{} ", p.replacement);
            }

            return Ok((fstart, fitems));
        }

        // Look for commands
        let items: Vec<Pair> = self
            .commands
            .iter()
            .filter(|w| w.starts_with(frag))
            .map(|w| Pair {
                display: w.into(),
                replacement: format!("{w} ").into(),
            })
            .collect();

        if !items.is_empty() {
            return Ok((start, items));
        }

        // Look for executables in path
        let items = find_path_executables(frag);
        if !items.is_empty() {
            if items.len() > 1 {
                let mut io = ShellIo::new();
                let mut last = self.last_frag.borrow_mut();

                if let (Some(first), Some(last)) = (items.first(), items.last()) {
                    let lcp = get_lcp(&first.replacement, &last.replacement);

                    if lcp != frag {
                        let lcp_str = lcp.to_string();

                        return Ok((
                            start,
                            vec![Pair {
                                replacement: lcp_str.clone(),
                                display: lcp_str,
                            }],
                        ));
                    }
                }

                return if last.as_deref() == Some(frag) {
                    *last = None;

                    let mut names: Vec<&str> = items.iter().map(|p| p.display.as_str()).collect();
                    names.sort_unstable();

                    // todo: standardize the initial prompt of $
                    io.out_line(&format!("\n{}", names.join("  ")))?;
                    io.out_raw(&format!("$ {line}"))?;

                    Ok((start, Vec::new()))
                } else {
                    *last = Some(frag.to_string());
                    print!("\x07");
                    Ok((start, Vec::new()))
                };
            }

            return Ok((start, items));
        }

        Ok((start, Vec::new()))
    }
}

fn get_lcp<'a>(first: &'a String, last: &'a String) -> &'a str {
    let mut i = 0;
    while i < first.len() && first.as_bytes()[i] == last.as_bytes()[i] {
        i += 1;
    }

    &first[..i]
}
