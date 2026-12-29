//! Filling a preset's variables and describing an analysis's fields for the model: what each
//! request's instructions say, whatever preset they come from.

use kalamu_core::{AnalysisSchema, Field, FieldKind, LanguageChoice, LineBreaks};

/// Values for a preset's variables.
#[derive(Debug, Clone, Default)]
pub struct RenderContext {
    pub languages: LanguageChoice,
    /// English names for the chosen languages, in order (`French`, `Mooré`).
    pub language_names: Vec<String>,
    pub speakers: Option<u32>,
    /// The researcher's choice for a text extraction's lines; it overrides the preset's own.
    pub line_breaks: Option<LineBreaks>,
    /// The languages are the ones the model writes its answers in (an analysis, a table of
    /// contents), not the source's.
    pub answers: bool,
}

/// Appended when the researcher chose how lines are kept. Stated as overriding the preset, whose
/// own instructions may say the opposite (the defaults write running text unless told
/// otherwise), so one choice works with every preset, the user's own included.
const AS_ON_PAGE: &str = "\n\n## Line breaks\n\nKeep the lines of the source: start a new line \
wherever a line ends on the page, keep end-of-line hyphens exactly as they are, and do not join \
lines or rejoin words split across lines. Separate paragraphs with a blank line. This overrides \
any instruction above about joining lines or removing hyphens.";

const RUNNING_TEXT: &str = "\n\n## Line breaks\n\nWrite running text: join the lines of each \
paragraph, rejoin a word split across two lines and drop its line-break hyphen, but keep real \
compound hyphens (as in arc-en-ciel or peut-être). Separate paragraphs with a blank line. This \
overrides any instruction above about keeping line breaks or end-of-line hyphens.";

/// `{languages}` for answers left in the source's language. Said outright, because a model
/// reading English instructions drifts into English on some pages and not on others.
const ANSWER_LANGUAGE_AUTO: &str = "the language the source is written in (the one most of it \
is in, when it mixes several), even though these instructions are in English";

/// Replaces `{languages}` and `{speakers}`. When the user chose languages but the template does
/// not mention them, a short note is appended so the choice still reaches the model; so is the
/// choice of line breaks.
pub fn render(template: &str, ctx: &RenderContext) -> String {
    let languages = languages(ctx);
    let mut out = fill(template, ctx);
    let explicit = matches!(ctx.languages, LanguageChoice::Explicit(_));
    if explicit && !ctx.language_names.is_empty() && !template.contains("{languages}") {
        out.push_str(&if ctx.answers {
            format!(
                "\n\n## Language\n\nWrite your answers in {languages}, whatever the language of \
                 the source; keep names as the source spells them."
            )
        } else {
            format!("\n\n## Language\n\nThe source is in {languages}.")
        });
    }
    match ctx.line_breaks {
        Some(LineBreaks::AsOnPage) => out.push_str(AS_ON_PAGE),
        Some(LineBreaks::RunningText) => out.push_str(RUNNING_TEXT),
        None => {}
    }
    out
}

/// What `{languages}` stands for.
fn languages(ctx: &RenderContext) -> String {
    match (ctx.language_names.is_empty(), ctx.answers) {
        (true, true) => ANSWER_LANGUAGE_AUTO.to_string(),
        (true, false) => "the language(s) of the source, detected automatically".to_string(),
        (false, _) => ctx.language_names.join(", "),
    }
}

/// The variables of `text` filled in, and nothing added: what a field's instructions become in
/// the schema sent, where [`render`]'s added sections have no place.
pub(crate) fn fill(text: &str, ctx: &RenderContext) -> String {
    let speakers = ctx
        .speakers
        .map(|n| n.to_string())
        .unwrap_or_else(|| "an unknown number of".into());
    text.replace("{languages}", &languages(ctx))
        .replace("{speakers}", &speakers)
}

/// The fields of `schema`, and the fields of their entries, with their instructions' variables
/// filled in ([`fill`]): the schema sent says what the prompt beside it says.
pub(crate) fn filled(schema: &AnalysisSchema, ctx: &RenderContext) -> AnalysisSchema {
    fn filled_fields(fields: &[Field], ctx: &RenderContext) -> Vec<Field> {
        fields
            .iter()
            .map(|f| Field {
                instructions: fill(&f.instructions, ctx),
                kind: match &f.kind {
                    FieldKind::Entries { fields: inner } => FieldKind::Entries {
                        fields: filled_fields(inner, ctx),
                    },
                    FieldKind::Cited {
                        fields: inner,
                        max,
                        answer,
                    } => FieldKind::Cited {
                        fields: filled_fields(inner, ctx),
                        max: *max,
                        answer: *answer,
                    },
                    other => other.clone(),
                },
                ..f.clone()
            })
            .collect()
    }
    AnalysisSchema {
        fields: filled_fields(&schema.fields, ctx),
    }
}

/// An analysis's fields in words, appended to its instructions: each field's name in the answer,
/// what kind of answer it takes, and what belongs in it.
pub fn describe(schema: &AnalysisSchema) -> String {
    let mut out = String::from(
        "\n\n## What to find\n\nAnswer with exactly these fields, filled from the document:\n",
    );
    describe_fields(&schema.fields, "", &mut out);
    out.push_str(
        "\n\nWrite each name or term in a list as the document spells it, and leave a list \
         empty when the document has nothing for it. Choose only from the values given, spelled \
         exactly as listed.",
    );
    out
}

/// One numbered line per field; an entries field's own fields indented under it.
fn describe_fields(fields: &[kalamu_core::Field], indent: &str, out: &mut String) {
    for (i, field) in fields.iter().enumerate() {
        let kind = match &field.kind {
            FieldKind::Entries { .. } => {
                "a list of entries, each with the fields below".to_string()
            }
            FieldKind::Cited {
                max, answer: true, ..
            } => format!(
                "{}, each with the fields below and, in `{}`, one or more quotations of the text that show it: for each, the number of the turn in `{}` and the words exactly as they stand there in `{}`; leave out an answer that no words of the text show, and give an empty list when none is left",
                match max {
                    Some(1) => "a list of at most one answer".to_string(),
                    Some(max) => format!("a list of answers (at most {max}), most important first"),
                    None => "a list of answers, most important first".to_string(),
                },
                kalamu_core::analysis::cited::QUOTES,
                kalamu_core::analysis::cited::TURN,
                kalamu_core::analysis::cited::WORDS,
            ),
            FieldKind::Cited { max, .. } => format!(
                "a list of entries{}, most important first, each with the fields below and one or more quotations of the text in `{}`: for each, the number of the turn in `{}` and the words exactly as said there in `{}`",
                max.map(|m| format!(" (at most {m})")).unwrap_or_default(),
                kalamu_core::analysis::cited::QUOTES,
                kalamu_core::analysis::cited::TURN,
                kalamu_core::analysis::cited::WORDS,
            ),
            FieldKind::Text => "text".to_string(),
            FieldKind::List { max: Some(max) } => {
                format!("a list of names or terms, at most {max}, most important first")
            }
            FieldKind::List { max: None } => {
                "a list of names or terms, most important first".to_string()
            }
            FieldKind::Choice { values } => format!("exactly one of: {}", values.join(", ")),
            FieldKind::Choices { values } => {
                format!("any of: {}; none if none applies", values.join(", "))
            }
        };
        out.push_str(&format!(
            "\n{indent}{}. {} (`{}`, {kind})",
            i + 1,
            field.label.trim(),
            field.key
        ));
        if !field.instructions.trim().is_empty() {
            out.push_str(&format!(": {}", field.instructions.trim()));
        }
        if field.reason {
            out.push_str(&format!(
                " Give the reason for your answer in one sentence in `{}`.",
                kalamu_core::analysis::reason_key(&field.key)
            ));
        }
        if let FieldKind::Entries { fields } | FieldKind::Cited { fields, .. } = &field.kind {
            describe_fields(fields, &format!("{indent}   "), out);
        }
    }
}
