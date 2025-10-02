use crate::command::ParsedCommand;
use crate::types::ShellResult;
use rustyline::completion::Pair;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::{env, fs, io};

pub fn execute_pipeline(left: &ParsedCommand, right: &ParsedCommand) -> ShellResult<()> {
    let mut left_process = Command::new(&left.command)
        .args(&left.args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let left_stdout = left_process.stdout.take().ok_or_else(|| io::Error::new(io::ErrorKind::Other, "failed to capture left stdout"))?;

    let mut right_process = Command::new(&right.command)
        .args(&right.args)
        .stdin(left_stdout)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()?;

    right_process.wait()?;
    left_process.wait()?;

    Ok(())
}

pub fn execute_path(executable_name: &str, args: &[String]) -> io::Result<(String, String)> {
    let output = Command::new(executable_name)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?
        .wait_with_output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

    Ok((stdout, stderr))
}

pub fn which(name: &str) -> Option<PathBuf> {
    let path_os = env::var_os("PATH")?;

    for dir in env::split_paths(&path_os) {
        let executable_dir = dir.join(name);

        if is_executable_path(&executable_dir) {
            return Some(executable_dir);
        }
    }

    None
}

pub fn find_path_executables(input: &str) -> Vec<Pair> {
    let mut executables = Vec::new();

    if let Some(path_os) = env::var_os("PATH") {
        for dir in env::split_paths(&path_os) {
            if let Ok(read_dir) = fs::read_dir(dir) {
                for entry in read_dir.flatten() {
                    let filename = entry.file_name();
                    let filename_str = filename.to_string_lossy();

                    if !filename_str.starts_with(input) {
                        continue;
                    }

                    let file_path = entry.path();

                    if is_executable_path(&file_path) {
                        executables.push(filename_str.to_string())
                    }
                }
            }
        }
    }

    executables
        .into_iter()
        .map(|display| {
            let replacement = format!("{display} ");

            Pair {
                display,
                replacement,
            }
        })
        .collect()
}

pub fn is_executable_path(path_buf: &PathBuf) -> bool {
    match fs::metadata(&path_buf) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return false;
            }

            let permissions = metadata.permissions();
            permissions.mode() & 0o111 != 0
        }
        Err(_) => false,
    }
}
