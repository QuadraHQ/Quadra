use crate::backend;
use nix::unistd::dup2_stderr;
use std::fs::{self, File};
use std::io;
use std::os::fd::{AsFd, OwnedFd};

const ERROR_LOG_FILE: &str = "tui.log";

pub struct ErrorLog {
    terminal: OwnedFd,
}

impl ErrorLog {
    pub fn keep_errors_off_the_screen() -> io::Result<Self> {
        let directory = backend::logs_directory();
        fs::create_dir_all(&directory)?;
        let log = File::create(directory.join(ERROR_LOG_FILE))?;
        let terminal = io::stderr().as_fd().try_clone_to_owned()?;
        show_panics_on(terminal.try_clone()?);
        dup2_stderr(&log)?;
        Ok(Self { terminal })
    }
}

impl Drop for ErrorLog {
    fn drop(&mut self) {
        let _ = dup2_stderr(&self.terminal);
    }
}

fn show_panics_on(terminal: OwnedFd) {
    let print_panic = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = dup2_stderr(&terminal);
        print_panic(panic);
    }));
}
