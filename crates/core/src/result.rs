use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    FieldAnswer, JobId, LanguageCode, ProviderError, ProviderId, RequestSetting, SetupId, SourceId,
    Timestamp,
};

/// One half of an open double-page spread, as seen on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PageHalf {
    Left,
    Right,
}

/// Which part of a source a piece covers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum PieceRef {
    /// One page of a PDF or image, numbered from 1 as in the original; `half` when a spread was
    /// split into two pages.
    Page {
        number: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        half: Option<PageHalf>,
    },
    /// One segment of a recording.
    Segment {
        index: u32,
        #[ts(type = "number")]
        start_ms: u64,
        #[ts(type = "number")]
        end_ms: u64,
    },
    /// A whole document, read at once: what an analysis covers, and a table of contents' second
    /// step.
    Whole,
    /// One stretch of a text file with no pages, cut at paragraph breaks, numbered from 1:
    /// what a correction of a long text file is sent in.
    Passage { number: u32 },
    /// One chapter of an EPUB book, numbered from 1 in reading order, with its title when known,
    /// and `part` (from 1) when a long chapter was cut into passages for correction or
    /// translation (#590).
    Chapter {
        number: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        part: Option<u32>,
    },
    /// One part of a text too long for its model to read at once, cut at whole turns
    /// (`number` from 1; `first` and `last`, inclusive, are the turns' numbers from 1, as the
    /// model is sent them): what a long interview is read in before its parts are brought
    /// together (`Whole`, after them).
    Turns { number: u32, first: u32, last: u32 },
}

impl PieceRef {
    pub fn page(number: u32) -> Self {
        Self::Page { number, half: None }
    }

    pub fn chapter(number: u32, title: Option<String>) -> Self {
        Self::Chapter {
            number,
            title,
            part: None,
        }
    }

    /// How the piece is labelled in exports: `3`, `3 (left)`, `00:20:00`, `Chapter 2: Title`.
    pub fn label(&self) -> String {
        match self {
            Self::Page { number, half: None } => number.to_string(),
            Self::Page {
                number,
                half: Some(PageHalf::Left),
            } => format!("{number} (left)"),
            Self::Page {
                number,
                half: Some(PageHalf::Right),
            } => format!("{number} (right)"),
            Self::Segment { start_ms, .. } => clock(*start_ms),
            Self::Whole => String::new(),
            Self::Passage { number } => format!("§{number}"),
            Self::Chapter {
                number,
                title,
                part,
            } => {
                let mut out = match title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                    Some(title) => format!("Chapter {number}: {title}"),
                    None => format!("Chapter {number}"),
                };
                if let Some(part) = part {
                    out.push_str(&format!(" (part {part})"));
                }
                out
            }
            Self::Turns { first, last, .. } => format!("turns {first}–{last}"),
        }
    }

    /// A stable string for cache keys and database rows.
    pub fn descriptor(&self) -> String {
        match self {
            Self::Page { number, half: None } => format!("page:{number}"),
            Self::Page {
                number,
                half: Some(half),
            } => format!("page:{number}:{half:?}").to_lowercase(),
            Self::Segment {
                index,
                start_ms,
                end_ms,
            } => format!("segment:{index}:{start_ms}-{end_ms}"),
            Self::Whole => "whole".to_string(),
            Self::Passage { number } => format!("passage:{number}"),
            Self::Chapter {
                number, part: None, ..
            } => format!("chapter:{number}"),
            Self::Chapter {
                number,
                part: Some(part),
                ..
            } => format!("chapter:{number}:{part}"),
            Self::Turns {
                number,
                first,
                last,
            } => format!("turns:{number}:{first}-{last}"),
        }
    }

    /// Whether the piece is one part of a long text read on the way to the whole: its answer is
    /// kept only through the step that brings the parts together (`Whole`), which stands for
    /// the document in reviews, exports, searches and the dictionary.
    pub fn is_window(&self) -> bool {
        matches!(self, Self::Turns { .. })
    }
}

/// `hh:mm:ss` for a position in a recording.
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// A moment as a line of a list says it: `1:02:03`, or `2:03` within the first hour.
pub fn short_clock(ms: u64) -> String {
    let (h, m, s) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// A timed stretch of a transcription.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Segment {
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    pub speaker: Option<String>,
    pub text: String,
    /// Set when the line is a subtitle a file had ([`crate::captions`]): its times and its line
    /// breaks are the file's own, and an export neither cuts it nor fills it in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cue: Option<CueMark>,
}

/// Which of a subtitle file's cues a timed line is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CueMark {
    /// Its place among the file's cues, from 1.
    pub number: u32,
    /// What the file calls it: an SRT file's number, a WebVTT file's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub id: Option<String>,
}

/// Where a block of text sits on its page, for a searchable PDF, ALTO and the review's overlay
/// ([`crate::regions`]): fractions of the page's width and height, measured from its top-left
/// corner as displayed. Only models that report layout give them: Mistral OCR and LightOnOCR
/// at block level, Tesseract down to each word, in `lines`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TextRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub text: String,
    /// The block's lines and their words, when the engine places them; empty when it reports
    /// the block alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<TextLine>>")]
    pub lines: Vec<TextLine>,
}

impl TextRegion {
    /// A block placed as a whole, without lines.
    pub fn block(x: f32, y: f32, width: f32, height: f32, text: impl Into<String>) -> Self {
        Self {
            x,
            y,
            width,
            height,
            text: text.into(),
            lines: Vec::new(),
        }
    }
}

/// A block's Markdown or HTML (tables) as the words a reader would search for: what a text
/// region holds for an engine that reports blocks of Markdown (Mistral OCR, LightOnOCR).
pub fn plain_words(content: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    for c in content.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let name = tag.trim_start_matches('/').to_ascii_lowercase();
                if name.starts_with("td") || name.starts_with("th") {
                    out.push(' ');
                } else if name.starts_with("tr") || name.starts_with("br") || name.starts_with('p')
                {
                    out.push('\n');
                }
            }
            _ if in_tag => tag.push(c),
            '*' | '_' | '`' => {}
            _ => out.push(c),
        }
    }
    out.lines()
        .map(|l| {
            l.trim()
                .trim_start_matches('#')
                .trim_start_matches(['-', '>'])
                .trim()
        })
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// A line of a [`TextRegion`], in the same page fractions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TextLine {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub words: Vec<TextWord>,
}

impl TextLine {
    /// The line's words joined by spaces.
    pub fn text(&self) -> String {
        let words: Vec<&str> = self.words.iter().map(|w| w.text.as_str()).collect();
        words.join(" ")
    }
}

/// A word of a [`TextLine`], with the engine's confidence in it where it gives one (0 to 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TextWord {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub confidence: Option<f32>,
}

/// What a provider call consumed, for cost tracking.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Usage {
    /// Every input token, including those read from or written to the provider's prompt cache.
    #[ts(type = "number")]
    pub input_tokens: u64,
    #[ts(type = "number")]
    pub output_tokens: u64,
    /// Seconds of audio billed, for per-minute pricing.
    pub audio_seconds: f64,
    /// Pages billed, for per-page pricing.
    pub pages: u32,
    /// The part of `input_tokens` read from the provider's prompt cache, at its lower price.
    #[serde(default)]
    #[ts(type = "number")]
    pub cached_input_tokens: u64,
    /// The part of `input_tokens` written to the prompt cache, which Claude bills above the
    /// normal price.
    #[serde(default)]
    #[ts(type = "number")]
    pub cache_write_tokens: u64,
    /// Sent through the provider's batch service, at its discount.
    #[serde(default)]
    pub batch: bool,
    /// The part of `cache_write_tokens` written to be kept an hour rather than five minutes
    /// (Claude's batches), which costs more to write.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[ts(as = "Option<f64>", optional)]
    pub cache_write_hour_tokens: u64,
    /// When the provider ran the request on more than one model (Claude answering on another
    /// model after a refusal), each billed attempt with the model that ran it, to be priced at
    /// that model's prices; the counts above are then their sum. Empty when one model answered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<Attempt>>", optional)]
    pub attempts: Vec<Attempt>,
}

/// One model's part of a call the provider ran on several ([`Usage::attempts`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Attempt {
    /// The model that ran it, as the provider names it.
    pub model: String,
    /// What it consumed; its own `attempts` are empty.
    pub usage: Usage,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl Usage {
    /// The usage, unless it counts nothing: what a refusal reported, if anything.
    pub fn reported(self) -> Option<Self> {
        let any = self.input_tokens > 0
            || self.output_tokens > 0
            || self.audio_seconds > 0.0
            || self.pages > 0;
        any.then_some(self)
    }

    /// Adds another call's usage to this one.
    pub fn add(&mut self, other: &Usage) {
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.audio_seconds += other.audio_seconds;
        self.pages += other.pages;
        self.cached_input_tokens += other.cached_input_tokens;
        self.cache_write_tokens += other.cache_write_tokens;
        self.cache_write_hour_tokens += other.cache_write_hour_tokens;
        self.batch |= other.batch;
        // Attempts belong to one call: a sum of several keeps only its totals.
        self.attempts.clear();
    }
}

/// Why an answer stopped before its end, as the provider reported it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CutReason {
    /// The model's output limit. Results stored before the reason was kept read as this one,
    /// the only reason they could have been marked for.
    #[default]
    Limit,
    /// A filter of the provider's (safety, copyright, a blocked term) stopped the answer.
    Filter,
    /// Anything else the provider reported (an interruption, a language it will not write…).
    Other,
    /// Kalamu stopped the answer while it was received, the model writing the same short
    /// stretch again and again at its end. Such an answer is never kept: the piece fails
    /// ([`crate::ProviderError::CutOff`]), to be read again or by another model, so no stored
    /// result holds this reason.
    Repetition,
}

impl CutReason {
    pub fn is_limit(&self) -> bool {
        *self == Self::Limit
    }
}

/// A quality warning noticed on a provider's answer after it was returned (#466).
///
/// AI output is immutable: the model's text and segments are stored unchanged, and these warnings
/// tell the researcher in the review view what to check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ResultWarning {
    /// Speaker labels were requested (`diarize: true`) and the model returned none (#384, #466).
    NoSpeakers,
    /// The model returned no speech text or segments for this piece.
    EmptyTranscript,
    /// One or more segment timestamps run backwards or extend past the piece's duration.
    BadTimestamps,
    /// A translation that is, word for word, the text it was made from: not translated, or in the
    /// language asked for already. Never stored: worked out from that text when it is asked for
    /// ([`crate::correction::given_back`]).
    Untranslated,
}

/// The result of processing one piece.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProcessOutput {
    pub text: String,
    /// Timed segments for transcriptions, with times relative to the start of the piece;
    /// empty for text extraction.
    #[serde(default)]
    pub segments: Vec<Segment>,
    pub detected_language: Option<LanguageCode>,
    #[serde(default)]
    pub usage: Usage,
    /// The exact model version the provider reports, which may differ from the name requested.
    pub model_version: Option<String>,
    /// An analysis's answers, one per field of its schema; `text` holds them as plain text.
    #[serde(default)]
    pub fields: Vec<FieldAnswer>,
    /// Text blocks and their place on the page, from models that report layout.
    #[serde(default)]
    pub regions: Vec<TextRegion>,
    /// The answer stopped before its end: what was read is kept, but the end of the piece may
    /// be missing.
    #[serde(default)]
    pub truncated: bool,
    /// Why it stopped, when `truncated`; left out of the stored answer when it was the output
    /// limit, so results written before it was kept read the same.
    #[serde(default, skip_serializing_if = "CutReason::is_limit")]
    pub cut_reason: CutReason,
    /// Where the answer's time went, as the provider measured it (Ollama's durations, #375):
    /// loading the model, reading, writing. Absent for a provider that does not say, and in
    /// answers kept before it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub timing: Option<crate::AnswerTiming>,
    /// A quick decision's answers, one per question, as probabilities alone
    /// ([`crate::decision`]); empty for every other task, and then left out of the stored
    /// answer, so results written before it read and write unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::Decision>>")]
    pub decisions: Vec<crate::Decision>,
    /// Quality warnings noticed on the answer (missing speakers, empty transcript, bad
    /// timestamps); empty for most answers, and omitted when empty so existing stored results
    /// read and write unchanged (#466).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ResultWarning>>")]
    pub warnings: Vec<ResultWarning>,
}

/// A cached result, keyed by [`crate::CacheKey`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StoredResult {
    pub cache_key: String,
    pub provider: ProviderId,
    pub model: String,
    pub output: ProcessOutput,
    /// What the request carried besides the prompt (reasoning effort, output limit…), as the
    /// provider set it when the piece was sent, so a later version that changes it never
    /// rewrites this result's record. Empty for results stored before it was kept.
    #[serde(default)]
    pub request: Vec<RequestSetting>,
    pub cost_usd: Option<f64>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub created_at: Timestamp,
    /// Where it was read and by what exact model, as they stood then: a server of the
    /// researcher's own by its name and address, and what the provider said of the model at the
    /// start of that run ([`crate::identity`]). `None` for a company's service, an engine inside
    /// Kalamu, and results stored before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_on: Option<crate::ReadOn>,
}

impl StoredResult {
    /// Whether its record says that the request carried `name` as `value`.
    pub fn sent_with(&self, name: &str, value: bool) -> bool {
        let value = value.to_string();
        self.request
            .iter()
            .any(|s| s.name == name && s.value == value)
    }
}

/// A call the provider billed though nothing could be kept from it: an analysis answer that
/// broke its fields and was asked for again, or pages read together whose marks could not be
/// used. Recorded so the cost shown is the cost charged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// The piece's position within its source, from 0.
    pub index: u32,
    pub usage: Usage,
    pub cost_usd: Option<f64>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PieceStatus {
    Pending,
    Running,
    /// Sent in a batch; the provider has not returned it yet.
    Submitted,
    Done,
    /// Done earlier with the same source and settings; not sent again.
    Cached,
    Failed,
}

impl PieceStatus {
    pub fn is_finished(self) -> bool {
        matches!(self, Self::Done | Self::Cached)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Submitted => "submitted",
            Self::Done => "done",
            Self::Cached => "cached",
            Self::Failed => "failed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "pending" => Self::Pending,
            "running" => Self::Running,
            "submitted" => Self::Submitted,
            "done" => Self::Done,
            "cached" => Self::Cached,
            "failed" => Self::Failed,
            _ => return None,
        })
    }
}

/// Progress of one piece of one source under one set-up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceState {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// Position within the source, from 0.
    pub index: u32,
    pub piece: PieceRef,
    pub status: PieceStatus,
    pub cache_key: Option<String>,
    /// A readable reason when the piece failed, in English: what the log, the exports and
    /// provenance write, and what the interface shows when `reason` is absent or unknown to it.
    pub error: Option<String>,
    /// The same failure as an id the interface words in its own language, when it had one;
    /// none for a piece that failed before Kalamu kept it, or for a failure without an id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<FailureReason>,
    pub attempts: u32,
    pub updated_at: Timestamp,
    /// When true, this piece was refused in a batch and must be sent on its own (so the
    /// provider's server-side fallback can answer it), even in economy mode.
    #[serde(default)]
    #[ts(skip)]
    pub alone: bool,
}

impl PieceState {
    /// Marks the piece failed for `error`: its English sentence, and its id for the interface.
    pub fn fail(&mut self, error: &ProviderError) {
        self.status = PieceStatus::Failed;
        self.error = Some(error.to_string());
        self.reason = Some(error.reason());
    }

    /// Marks the piece failed for a reason that is not a provider's error: its English
    /// `sentence`, and the id the interface words it from (a file that could not be cut, a
    /// source not opened, a table of contents not combined, a batch given up on).
    pub fn fail_saying(&mut self, sentence: impl Into<String>, reason: FailureReason) {
        self.status = PieceStatus::Failed;
        self.error = Some(sentence.into());
        self.reason = Some(reason);
    }

    /// Forgets why the piece failed, as it is read again or was read.
    pub fn clear_error(&mut self) {
        self.error = None;
        self.reason = None;
    }
}

/// Why a piece failed, as the interface words it: the same shape as a command's error (an id
/// its translation files know, the untranslated technical detail shown after the sentence, and
/// the values the sentence names), so one function turns either into a sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FailureReason {
    /// `provider.out_of_memory`, `provider.cut_off_repetition`…
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub params: Option<BTreeMap<String, String>>,
}

impl FailureReason {
    /// The id alone, for a sentence that needs nothing more.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            detail: None,
            params: None,
        }
    }

    /// With the untranslated technical words shown after the sentence (a library's or FFmpeg's
    /// own), left out when there are none.
    pub fn with_detail(mut self, detail: &str) -> Self {
        let detail = detail.trim();
        self.detail = (!detail.is_empty()).then(|| detail.to_string());
        self
    }

    /// With a value the sentence names (`page`, `file`).
    pub fn with_param(mut self, key: &str, value: impl Into<String>) -> Self {
        self.params
            .get_or_insert_with(BTreeMap::new)
            .insert(key.to_string(), value.into());
        self
    }
}
