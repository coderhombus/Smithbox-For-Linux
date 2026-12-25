//! Minimal logger: one line per event to the console and/or a file.

use std::{
    fs::File,
    io::Write,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
pub struct Log {
    file: Option<Mutex<File>>,
    echo: bool,
}

impl Log {
    pub fn console() -> Self {
        Self {
            file: None,
            echo: true,
        }
    }

    /// Starts a new log file. Logging is best effort: if it cannot be created there is no log.
    pub fn file(path: &Path) -> Self {
        Self {
            file: File::create(path).ok().map(Mutex::new),
            echo: false,
        }
    }

    pub fn info(&self, message: impl AsRef<str>) {
        self.write("INFO ", message.as_ref());
    }
    pub fn warn(&self, message: impl AsRef<str>) {
        self.write("WARN ", message.as_ref());
    }
    pub fn error(&self, message: impl AsRef<str>) {
        self.write("ERROR", message.as_ref());
    }

    fn write(&self, level: &str, message: &str) {
        if self.echo {
            println!("{level} {message}");
        }
        if let Some(file) = &self.file {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let (h, m, s) = (now / 3600 % 24, now / 60 % 60, now % 60);
            let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
            let _ = writeln!(file, "{h:02}:{m:02}:{s:02}Z {level} {message}");
        }
    }
}
