use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::{env, fs, io};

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
