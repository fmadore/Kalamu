//! The choices a set-up is made of, as they are typed.

use std::path::PathBuf;

use clap::Args;

/// The choices a set-up is made of, as `pipelines new` and `run` without `--pipeline` take
/// them.
#[derive(Args, Debug, Default, Clone)]
pub struct Choices {
    /// The task (text_extraction for OCR and HTR); the prompt's, or the model's only one, by
    /// default.
    #[arg(long)]
    pub task: Option<String>,
    /// The model, as `models` lists it: its id, or provider/id. Repeat it to compare models:
    /// each is a set-up of its own, run on the same files. The model Kalamu's New job starts
    /// with for the task otherwise.
    #[arg(long = "model", value_name = "MODEL")]
    pub models: Vec<String>,
    /// The prompt, as `prompts` lists it: its id or name, or the end of a ready-made one's id
    /// (handwritten, printed, newspaper); the task's default otherwise. Once for every model,
    /// or once per --model, in the same order.
    #[arg(long = "prompt", value_name = "PROMPT")]
    pub prompts: Vec<String>,
    /// How much the model thinks, among the levels `models` lists for it; the level `models
    /// --task` stars for the task otherwise. Once for every model, or once per --model, in the
    /// same order.
    #[arg(long = "reasoning", value_name = "LEVEL")]
    pub reasoning: Vec<String>,
    /// The documents' languages (fr, ar…), repeated or separated by commas; detected otherwise.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    pub languages: Vec<String>,
    /// fast, or economy (batch) for the provider's batch service: about half the price, results
    /// within a day. Fast otherwise.
    #[arg(long, value_name = "PACE")]
    pub pace: Option<String>,
    /// The formats to write (txt, docx, alto, page-xml…), repeated or separated by commas;
    /// those New job ticks for the task otherwise.
    #[arg(long = "format", value_name = "FORMAT", value_delimiter = ',')]
    pub formats: Vec<String>,
    /// For quick_decision: the questions to ask of each file, a question set saved in Kalamu
    /// (Prompts › Question sets, or `kalamu-cli questions`), by its name (any case) or id.
    #[arg(long, value_name = "SET", conflicts_with = "questions_file")]
    pub questions: Option<String>,
    /// For quick_decision: the questions to ask of each file, from a file of question sets as
    /// Kalamu exports it; its first set unless --question-set names another.
    #[arg(long, value_name = "FILE")]
    pub questions_file: Option<PathBuf>,
    /// With --questions-file: the set to ask, by its name (any case), when the file holds
    /// several.
    #[arg(long, value_name = "NAME", requires = "questions_file")]
    pub question_set: Option<String>,
    /// For quick_decision: how finely pictures and PDF pages are read (low, medium or high, as
    /// `models --task quick_decision` lists them); the model's default otherwise.
    #[arg(long, value_name = "LEVEL")]
    pub resolution: Option<String>,
    /// Label for each set-up (shown in comparisons and file names); once for a single model, or
    /// once per --model in the same order.
    #[arg(long = "label", value_name = "LABEL")]
    pub labels: Vec<String>,
    /// Names and words to spell for audio transcription (people, places, terms), repeated or
    /// separated by commas.
    #[arg(long = "vocabulary", value_name = "TERM", value_delimiter = ',')]
    pub vocabulary: Vec<String>,
    /// A file of names and words to spell for audio transcription (one term per line).
    #[arg(long, value_name = "FILE")]
    pub vocabulary_file: Option<PathBuf>,
    /// Translate speech into English instead of transcribing in the language spoken (models that
    /// support translation only, such as Whisper Large v3).
    #[arg(long)]
    pub translate: bool,
    /// Label speakers in audio transcription (overrides the model's default).
    #[arg(long, conflicts_with = "no_diarize")]
    pub diarize: bool,
    /// Do not label speakers in audio transcription (lets Gemini Transcribe 1 read hour-long
    /// pieces).
    #[arg(long, conflicts_with = "diarize")]
    pub no_diarize: bool,
    /// Omit timestamps in audio transcription.
    #[arg(long)]
    pub no_timestamps: bool,
    /// Expected number of speakers for audio transcription (offline diarisation and prompts).
    #[arg(long, value_name = "N")]
    pub speakers: Option<u32>,
    /// Read each page of a records analysis with the last entry read on the page before (#54).
    #[arg(long)]
    pub page_before: bool,
    /// Send each page's rendered image alongside its text when correcting text (#262).
    #[arg(long)]
    pub with_page: bool,
    /// For translation: a glossary (#167), a text file with one term a line and the translation
    /// to use, `medersa | médersa = madrasa`. Each page is sent only the terms it holds.
    /// `projects dictionary <PROJECT> glossary` writes one from a project's dictionary.
    #[arg(long, value_name = "FILE")]
    pub glossary: Option<PathBuf>,
}

impl Choices {
    /// Whether anything of a set-up was typed: `run` then makes one rather than reading a
    /// saved pipeline.
    pub fn any(&self) -> bool {
        self.task.is_some()
            || !self.models.is_empty()
            || !self.prompts.is_empty()
            || !self.reasoning.is_empty()
            || !self.languages.is_empty()
            || self.pace.is_some()
            || !self.formats.is_empty()
            || self.questions.is_some()
            || self.questions_file.is_some()
            || self.resolution.is_some()
            || !self.labels.is_empty()
            || !self.vocabulary.is_empty()
            || self.vocabulary_file.is_some()
            || self.translate
            || self.diarize
            || self.no_diarize
            || self.no_timestamps
            || self.speakers.is_some()
            || self.page_before
            || self.with_page
            || self.glossary.is_some()
    }
}
