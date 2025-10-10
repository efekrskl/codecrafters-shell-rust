use crate::parse::OutputTarget;
use crate::shell_io::Dest::{Stderr, Stdout};
use std::fs::{File, OpenOptions};
use std::io;
use std::io::Write;

pub enum Dest {
    Stdout,
    Stderr,
    FileDest(File),
}

pub struct ShellIo {
    out: Dest,
    err: Dest,
}

#[derive(Debug)]
pub struct Redirs {
    pub out: OutputTarget,
    pub err: OutputTarget,
}

impl ShellIo {
    pub fn new() -> Self {
        Self {
            out: Stdout,
            err: Stderr,
        }
    }

    pub fn from_redirs(redirs: &Redirs) -> io::Result<Self> {
        Ok(Self {
            out: open_dest(&redirs.out)?,
            err: open_dest(&redirs.err)?,
        })
    }

    #[inline]
    pub fn out_line(&mut self, s: &str) -> io::Result<()> {
        write_dest(&mut self.out, s, true)
    }

    #[inline]
    pub fn out_raw(&mut self, s: &str) -> io::Result<()> {
        write_dest(&mut self.out, s, false)
    }

    #[inline]
    pub fn err_line(&mut self, s: &str) -> io::Result<()> {
        write_dest(&mut self.err, s, true)
    }

    #[inline]
    pub fn err_raw(&mut self, s: &str) -> io::Result<()> {
        write_dest(&mut self.err, s, false)
    }
}

fn write_dest(dest: &mut Dest, s: &str, nl: bool) -> io::Result<()> {
    match dest {
        Dest::Stdout => {
            let mut lock = io::stdout().lock();
            if nl {
                writeln!(lock, "{s}")?
            } else {
                write!(lock, "{s}")?
            }
            lock.flush()
        }
        Dest::Stderr => {
            let mut lock = io::stderr().lock();
            if nl {
                writeln!(lock, "{s}")?
            } else {
                write!(lock, "{s}")?
            }
            lock.flush()
        }
        Dest::FileDest(file) => {
            if nl {
                writeln!(file, "{s}")?
            } else {
                write!(file, "{s}")?
            }
            file.flush()
        }
    }
}

fn open_dest(output_target: &OutputTarget) -> io::Result<Dest> {
    match output_target {
        OutputTarget::Stdout => Ok(Dest::Stdout),
        OutputTarget::NewFile(p) => {
            let f = OpenOptions::new()
                .write(true)
                .truncate(true)
                .create(true)
                .open(p)?;
            Ok(Dest::FileDest(f))
        }
        OutputTarget::AppendFile(p) => {
            let f = OpenOptions::new().append(true).create(true).open(p)?;
            Ok(Dest::FileDest(f))
        }
    }
}
