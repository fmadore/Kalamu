//! What a shared file says it is, so that each import refuses another kind's file by name: a
//! file of prompts and one of question sets are told apart before either is read.

use serde::Deserialize;

use crate::{FILE_FORMAT, LEGACY_FILE_FORMAT, questions, register_checks};

/// The `format` a shared file says it is, read before the rest of it.
pub(crate) fn file_format(json: &str) -> Result<String, serde_json::Error> {
    #[derive(Deserialize)]
    struct Format {
        format: String,
    }
    serde_json::from_str::<Format>(json).map(|f| f.format)
}

/// What a shared file of another kind is, for the sentence that refuses it.
pub(crate) fn what_file(format: &str) -> String {
    match format {
        questions::FILE_FORMAT => {
            "it holds question sets, which are imported as question sets".to_string()
        }
        register_checks::FILE_FORMAT => {
            "it holds register check sets, which are imported as register checks".to_string()
        }
        FILE_FORMAT | LEGACY_FILE_FORMAT => {
            "it holds prompts, which are imported as prompts".to_string()
        }
        other => format!("it says it is {other:?}"),
    }
}
