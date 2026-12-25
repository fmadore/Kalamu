//! The temperature and the seed of a request to a server of the researcher's own (#372), as
//! sent and as recorded with each answer.
//!
//! The temperature is sent only when the set-up gives one; otherwise the server's own default
//! for the model applies, which the answer's record says, the value itself being part of the
//! model's identity where the server states it ([`kalamu_core::ModelIdentity::temperature`]).
//! No low temperature is forced for reading pages: nothing has yet measured what it does to the
//! reading, or to answers that repeat themselves. A model asked for its pages in blocks is the
//! exception: its set-up gives the temperature its authors read at
//! ([`kalamu_core::page_blocks::TEMPERATURE`]). A seed is never sent: a fixed seed gives the
//! same answer again on one machine, not on another, so it would promise more than it keeps.

use kalamu_core::{RequestSetting, SetupOptions};
use serde_json::{Value, json};

use super::Dialect;

/// What the record says when the set-up gives no temperature.
const SERVER_DEFAULT: &str = "not sent: the server's default for the model applies";
/// What the record says of the seed.
const NO_SEED: &str =
    "not sent: a fixed seed repeats an answer on one machine, not across machines";

/// Where `dialect` takes the temperature in a request's body.
fn place(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::Ollama => "options.temperature",
        Dialect::OpenAi => "temperature",
    }
}

/// Adds the set-up's temperature, if it gives one, to a request's `body`.
pub(super) fn apply(body: &mut Value, dialect: Dialect, options: &SetupOptions) {
    let Some(temperature) = options.temperature else {
        return;
    };
    match dialect {
        Dialect::Ollama => body["options"]["temperature"] = json!(temperature),
        Dialect::OpenAi => body["temperature"] = json!(temperature),
    }
}

/// What an answer's record says of its temperature and seed.
pub(super) fn recorded(dialect: Dialect, options: &SetupOptions) -> Vec<RequestSetting> {
    let temperature = match options.temperature {
        Some(t) => RequestSetting::new(place(dialect), t),
        None => RequestSetting::new("temperature", SERVER_DEFAULT),
    };
    vec![temperature, RequestSetting::new("seed", NO_SEED)]
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_temperature_is_sent_only_when_the_set_up_gives_one() {
        let mut body = json!({ "options": { "num_ctx": 8192 } });
        apply(&mut body, Dialect::Ollama, &SetupOptions::default());
        assert_eq!(body, json!({ "options": { "num_ctx": 8192 } }));
        let given = SetupOptions {
            temperature: Some(0.5),
            ..SetupOptions::default()
        };
        apply(&mut body, Dialect::Ollama, &given);
        assert_eq!(body["options"]["temperature"], json!(0.5));
        let mut chat = json!({ "max_tokens": 10 });
        apply(&mut chat, Dialect::OpenAi, &given);
        assert_eq!(chat["temperature"], json!(0.5));
    }

    #[test]
    fn the_record_says_what_was_left_to_the_server() {
        let left = recorded(Dialect::Ollama, &SetupOptions::default());
        assert_eq!(left[0].name, "temperature");
        assert!(
            left[0].value.contains("server's default"),
            "{}",
            left[0].value
        );
        assert_eq!(left[1].name, "seed");
        assert!(left[1].value.starts_with("not sent"), "{}", left[1].value);
        let given = SetupOptions {
            temperature: Some(0.5),
            ..SetupOptions::default()
        };
        let sent = recorded(Dialect::OpenAi, &given);
        assert_eq!(
            (sent[0].name.as_str(), sent[0].value.as_str()),
            ("temperature", "0.5")
        );
    }
}
