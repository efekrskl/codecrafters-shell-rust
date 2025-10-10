use crate::command::ParsedCommand;
use crate::types::ShellResult;
use nix::libc::dup2;
use nix::sys::wait::waitpid;
use nix::unistd::{close, fork, pipe, ForkResult, Pid};
use rustyline::completion::Pair;
use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::{env, fs, io};

enum Handle {
    Proc(std::process::Child),
    Pid(Pid),
}

fn ioerr(err: nix::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, err)
}

fn run_builtin_process(cmd: &ParsedCommand) -> i32 {
    if cmd.execute(None).is_ok() {
        0
    } else {
        1
    }
}

fn run_builtin_child(
    cmd: &ParsedCommand,
    stdin_fd: RawFd,
    stdout_fd: RawFd,
    stderr_fd: RawFd,
) -> ! {
    unsafe {
        let _ = dup2(stdin_fd, 0);
        let _ = dup2(stdout_fd, 1);
        let _ = dup2(stderr_fd, 2);

        if stdin_fd != 0 {
            let _ = close(stdin_fd);
        }
        if stdout_fd != 1 {
            let _ = close(stdout_fd);
        }
        if stderr_fd != 2 {
            let _ = close(stderr_fd);
        }

        let code = run_builtin_process(cmd);

        libc::_exit(code);
    }
}

fn wait_handle(handle: Handle) -> io::Result<()> {
    match handle {
        Handle::Proc(mut child) => {
            let _ = child.wait()?;
        }
        Handle::Pid(pid) => {
            let _ = waitpid(pid, None).map_err(ioerr)?;
        }
    }

    Ok(())
}

pub fn execute_multi_pipeline(cmds: Vec<ParsedCommand>) -> ShellResult<()> {
    let mut prev_r: Option<OwnedFd> = None;
    let mut handles: Vec<Handle> = Vec::with_capacity(cmds.len());

    for (i, cmd) in cmds.iter().enumerate() {
        let is_last = cmds.len() == i + 1;

        let (next_r, next_w) = if !is_last {
            let (r, w) = pipe().map_err(ioerr)?;

            (Some(r), Some(w))
        } else {
            (None, None)
        };

        let stdin_stdio = match &prev_r {
            Some(r) => Stdio::from(File::from(r.try_clone()?)),
            None => Stdio::inherit(),
        };
        let stdout_stdio = match &next_w {
            Some(w) => Stdio::from(File::from(w.try_clone()?)),
            None => Stdio::inherit(),
        };

        let handle: Handle = if cmd.is_builtin() {
            match unsafe { fork() }.map_err(ioerr)? {
                ForkResult::Child => unsafe {
                    if let Some(r) = &prev_r {
                        dup2(r.as_raw_fd(), 0);
                    }
                    if let Some(w) = &next_w {
                        dup2(w.as_raw_fd(), 1);
                    }

                    drop(prev_r);
                    drop(next_r);
                    drop(next_w);

                    run_builtin_child(cmd, 0, 1, 2);
                }
                ForkResult::Parent { child } => Handle::Pid(child),
            }
        } else {
            let proc = Command::new(&cmd.command)
                .args(&cmd.args)
                .stdin(stdin_stdio)
                .stdout(stdout_stdio)
                .stderr(Stdio::inherit())
                .spawn()
                .map(Handle::Proc)?;

            proc
        };

        if let Some(w) = next_w {
            drop(w);
        }
        if let Some(r) = prev_r.take() {
            drop(r);
        }
        prev_r = next_r;

        handles.push(handle);
    }

    if let Some(r) = prev_r.take() {
        drop(r);
    }

    for h in handles.into_iter().rev() {
        let _ = wait_handle(h)?;
    }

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
