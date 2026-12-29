//! What the command line writes: plain lines for a person by default, or one JSON object a line
//! with `--json`, for a script. Errors go to the standard error as a sentence either way, and as
//! a JSON line too with `--json`.

use std::fmt::Display;

use serde_json::{Value, json};

use crate::session;

/// Where lines go, and in which form.
#[derive(Debug, Clone, Copy, Default)]
pub struct Out {
    pub json: bool,
    /// With `json`: the line a person would read, in each JSON line (`said`), and the notes for
    /// a person as they are. What `watch` asks of the readings it starts, which it follows by
    /// the one and shows by the other.
    pub said: bool,
}

impl Out {
    /// A line: `human` for a person, `machine` with `--json`.
    pub fn say(&self, human: impl Display, machine: Value) {
        #[cfg(test)]
        listed(&machine);
        if !self.json {
            print(human);
        } else if self.said {
            let mut machine = machine;
            machine["said"] = json!(human.to_string());
            print(machine);
        } else {
            print(machine);
        }
    }

    /// A note for a person only (a header, a hint), never in `--json`.
    pub fn note(&self, human: impl Display) {
        if !self.json || self.said {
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

/// Every event name `--json` can print, as `tests/events.txt` lists them: the contract scripts
/// read, held to the code by `tests/events.rs`.
#[cfg(test)]
pub(crate) fn known_events() -> std::collections::BTreeSet<&'static str> {
    include_str!("tests/events.txt").lines().collect()
}

/// In the tests, a `--json` line names its event, and one the list holds: a name handed in as
/// a value, which reading the source does not find, is caught when a test prints it.
#[cfg(test)]
fn listed(machine: &Value) {
    let event = machine.get("event").and_then(Value::as_str);
    assert!(
        event.is_some_and(|name| known_events().contains(name)),
        "a --json line with no event, or one crates/cli/src/tests/events.txt does not list: \
         {machine}"
    );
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

/// A rate as a percentage, or a dash when there is none.
pub fn percent(rate: Option<f64>) -> String {
    rate.map_or_else(|| "–".into(), |r| format!("{:.1}%", r * 100.0))
}

/// The first eight characters of an id, as `jobs` lists it; any unique start is accepted back.
pub fn short(id: impl Display) -> String {
    id.to_string().chars().take(8).collect()
}
