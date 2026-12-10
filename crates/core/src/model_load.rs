//! How a model runs on its server, and how long its answers took (#375).
//!
//! A server of the researcher's own may say, for a model it holds in memory, how much memory it
//! takes, how much of that is in the graphics memory, the context it was loaded with and when
//! it will be unloaded ([`ModelLoad`]: Ollama's `GET /api/ps`). A model only partly in the
//! graphics memory runs many times slower, which is the commonest reason a page takes long;
//! a computer that runs it on the processor alone is said in its own words, not as a fault. A
//! provider that says nothing (a company's service, an engine inside Kalamu) leaves it unsaid:
//! [`crate::Provider::loaded`].
//!
//! Each answer may also say where its time went ([`AnswerTiming`]: loading the model, reading
//! what was sent, writing the answer), kept with the result, so that provenance can say it and
//! New job can say how long a page takes on a server for a model that has read pages there.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where a loaded model runs, from the share of it in the graphics memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LoadPlace {
    /// Wholly in the graphics memory (or a Mac's memory, which the graphics processor shares).
    Graphics,
    /// Partly in the graphics memory, the rest on the processor: many times slower.
    Partly,
    /// On the processor alone: a computer without a graphics processor the server uses, or
    /// one whose graphics memory had no room.
    Processor,
}

/// A model the server holds in memory, as it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelLoad {
    /// The model's name on the server (`gemma3:4b`).
    pub model: String,
    /// Its size in memory, in bytes.
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// How much of it is in the graphics memory, in bytes.
    #[ts(type = "number")]
    pub graphics_bytes: u64,
    /// The context it was loaded with, in tokens, where the server says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub context: Option<u32>,
    /// When the server will unload it if no request comes, as the server writes it (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub until: Option<String>,
    /// Where it runs, from the two sizes.
    pub place: LoadPlace,
    /// The share of it in the graphics memory, in whole percent, rounded down.
    pub graphics_percent: u8,
}

impl ModelLoad {
    pub fn new(
        model: impl Into<String>,
        size_bytes: u64,
        graphics_bytes: u64,
        context: Option<u32>,
        until: Option<String>,
    ) -> Self {
        let graphics_bytes = graphics_bytes.min(size_bytes);
        let place = if graphics_bytes == 0 {
            LoadPlace::Processor
        } else if graphics_bytes >= size_bytes {
            LoadPlace::Graphics
        } else {
            LoadPlace::Partly
        };
        let graphics_percent = if size_bytes == 0 {
            0
        } else {
            (u128::from(graphics_bytes) * 100 / u128::from(size_bytes)) as u8
        };
        Self {
            model: model.into(),
            size_bytes,
            graphics_bytes,
            context,
            until,
            place,
            graphics_percent,
        }
    }

    /// Whether it is not wholly in the graphics memory, which is what makes a page slow.
    pub fn slowed(&self) -> bool {
        self.place != LoadPlace::Graphics
    }
}

/// Where an answer's time went, as the provider measured it, in milliseconds. Kept with the
/// result (in its answer's record, beside the tokens counted), never in the cache key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerTiming {
    /// The whole request, loading included.
    #[ts(type = "number")]
    pub total_ms: u64,
    /// Loading the model into memory first; next to nothing when it was already loaded.
    #[ts(type = "number")]
    pub load_ms: u64,
    /// Reading what was sent (the prompt, the page).
    #[ts(type = "number")]
    pub reading_ms: u64,
    /// Writing the answer.
    #[ts(type = "number")]
    pub writing_ms: u64,
}

impl AnswerTiming {
    /// The time of the answer itself, the model's loading left apart.
    pub fn answer_ms(&self) -> u64 {
        self.total_ms.saturating_sub(self.load_ms)
    }

    /// Whether the model was loaded for this answer: more than a second spent loading it.
    pub fn loaded_first(&self) -> bool {
        self.load_ms > LOADED_FIRST_MS
    }
}

/// Past this, an answer's loading time is the model being loaded, not the few milliseconds a
/// server takes to find a model already in memory.
const LOADED_FIRST_MS: u64 = 1_000;

/// How long a page takes on a server, from the pages a model read there last (#375): what New
/// job says for a model that has read pages before.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PagePace {
    /// Seconds an answer took, the model's loading left apart: the average of `pages`.
    pub seconds: f32,
    /// How many answers it is measured over.
    pub pages: u32,
    /// Seconds the model took to load, the last time it was loaded for a page; `None` when
    /// none of these pages loaded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub loading_seconds: Option<f32>,
}

impl PagePace {
    /// The pace of `timings`, newest first; `None` when there are none.
    pub fn of(timings: &[AnswerTiming]) -> Option<Self> {
        if timings.is_empty() {
            return None;
        }
        let answers: u64 = timings.iter().map(AnswerTiming::answer_ms).sum();
        let pages = timings.len() as u32;
        Some(Self {
            seconds: answers as f32 / pages as f32 / 1_000.0,
            pages,
            loading_seconds: timings
                .iter()
                .find(|t| t.loaded_first())
                .map(|t| t.load_ms as f32 / 1_000.0),
        })
    }
}

/// Where the time of a document's pages went, as `provenance.json` records it (#375): the sum
/// of the timings kept with its pieces' results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceTiming {
    /// The pieces whose results kept a timing.
    pub pieces: u32,
    /// Of these, those for which the model was loaded first.
    pub loaded: u32,
    #[ts(type = "number")]
    pub total_ms: u64,
    #[ts(type = "number")]
    pub load_ms: u64,
    #[ts(type = "number")]
    pub reading_ms: u64,
    #[ts(type = "number")]
    pub writing_ms: u64,
}

impl ProvenanceTiming {
    /// The sum of `timings`; `None` when there are none.
    pub fn of(timings: &[AnswerTiming]) -> Option<Self> {
        if timings.is_empty() {
            return None;
        }
        Some(timings.iter().fold(
            Self {
                pieces: 0,
                loaded: 0,
                total_ms: 0,
                load_ms: 0,
                reading_ms: 0,
                writing_ms: 0,
            },
            |sum, t| Self {
                pieces: sum.pieces + 1,
                loaded: sum.loaded + u32::from(t.loaded_first()),
                total_ms: sum.total_ms + t.total_ms,
                load_ms: sum.load_ms + t.load_ms,
                reading_ms: sum.reading_ms + t.reading_ms,
                writing_ms: sum.writing_ms + t.writing_ms,
            },
        ))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_model_s_place_follows_its_share_in_the_graphics_memory() {
        let whole = ModelLoad::new("gemma3:4b", 4_000, 4_000, Some(4_096), None);
        assert_eq!(
            (whole.place, whole.graphics_percent),
            (LoadPlace::Graphics, 100)
        );
        assert!(!whole.slowed());
        let part = ModelLoad::new("gemma3:12b", 9_000, 6_000, None, None);
        assert_eq!((part.place, part.graphics_percent), (LoadPlace::Partly, 66));
        assert!(part.slowed());
        // The maintainer's Windows ARM64 PC of 9 December: everything on the processor.
        let none = ModelLoad::new("gemma3:4b", 3_100, 0, Some(32_768), None);
        assert_eq!(
            (none.place, none.graphics_percent),
            (LoadPlace::Processor, 0)
        );
        // A server that says more in the graphics memory than in all is read as wholly there.
        let odd = ModelLoad::new("m", 10, 12, None, None);
        assert_eq!((odd.place, odd.graphics_bytes), (LoadPlace::Graphics, 10));
        assert_eq!(ModelLoad::new("m", 0, 0, None, None).graphics_percent, 0);
    }

    #[test]
    fn a_page_s_pace_leaves_the_loading_apart() {
        let loaded = AnswerTiming {
            total_ms: 92_000,
            load_ms: 12_000,
            reading_ms: 30_000,
            writing_ms: 50_000,
        };
        let warm = AnswerTiming {
            total_ms: 70_005,
            load_ms: 5,
            reading_ms: 20_000,
            writing_ms: 50_000,
        };
        assert!(loaded.loaded_first() && !warm.loaded_first());
        let pace = PagePace::of(&[warm, loaded]).unwrap();
        assert_eq!(pace.pages, 2);
        assert!((pace.seconds - 75.0).abs() < 0.01, "{}", pace.seconds);
        assert_eq!(pace.loading_seconds, Some(12.0));
        let never = PagePace::of(&[warm]).unwrap();
        assert_eq!(never.loading_seconds, None);
        assert_eq!(PagePace::of(&[]), None);
        let sum = ProvenanceTiming::of(&[warm, loaded]).unwrap();
        assert_eq!((sum.pieces, sum.loaded), (2, 1));
        assert_eq!((sum.total_ms, sum.load_ms), (162_005, 12_005));
        assert_eq!(ProvenanceTiming::of(&[]), None);
    }
}
