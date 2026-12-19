//! What the command line writes: plain lines for a person by default, or one JSON object a line
//! with `--json`, for a script. Errors go to the standard error as a sentence either way, and as
//! a JSON line too with `--json`.

use std::fmt::Display;

use serde_json::{Value, json};

use crate::session;

/// Where lines go, and in which form.
#[derive(Debug, Clone, Copy)]
pub struct Out {
    pub json: bool,
}

impl Out {
    /// A line: `human` for a person, `machine` with `--json`.
    pub fn say(&self, human: impl Display, machine: Value) {
        if self.json {
            print(machine);
        } else {
            print(human);
        }
    }

    /// A note for a person only (a header, a hint), never in `--json`.
    pub fn note(&self, human: impl Display) {
        if !self.json {
            print(human);
        }
    }

    /// The error a command ended with, and its exit code.
    pub fn error(&self, message: impl Display, code: u8) {
        session::write_stderr_line(&format!("kalamu-cli: {message}"));
        if self.json {
            print(json!({ "event": "error", "message": message.to_string(), "exit_code": code }));
        }
    }
}

/// One line on the standard output. A reader that went away (`| head`) is no error: the
/// command goes on, a job to its end, and its exit code still says how it ended.
fn print(line: impl Display) {
    session::write_stdout_line(&line.to_string());
}

/// A price in US dollars as the app shows it, or a dash when unknown.
pub fn usd(value: Option<f64>) -> String {
    value.map_or_else(|| "–".into(), |v| format!("${v:.4}"))
}

/// The first eight characters of an id, as `jobs` lists it; any unique start is accepted back.
pub fn short(id: impl Display) -> String {
    id.to_string().chars().take(8).collect()
}
