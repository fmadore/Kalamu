//! The engine with a fake provider, an in-memory store and real PDFs in a temporary folder.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use kalamu_core::{
    CacheKey, ExportFormat, FieldAnswer, FieldKind, FieldValue, OutputDestination, OutputSettings,
    PreparedInput, ProcessOutput, ProcessRequest, Task, Usage,
};
use kalamu_store::SqliteStore;

use super::*;
use kalamu_core::{JobStatus, PieceStatus, ProviderError, StoreError};

mod accents;
mod agreement;
mod analysis;
mod answers;
mod attention;
mod batch;
mod broken_run;
mod brought;
mod choosing;
mod cited;
mod compare_asked;
mod compare_with;
mod compared;
mod consent;
mod contents;
mod costs;
mod cut_off;
mod cuts;
mod decisions;
mod drawn;
mod drawn_export;
mod drawn_regions;
mod economy_priced;
mod estimates;
mod every_page;
mod folded_regions;
mod freshness;
mod full;
mod given;
mod given_back;
mod glossary;
mod guessed_lines;
mod identity;
mod images;
mod in_blocks;
mod jobs;
mod kept;
mod labels;
mod large;
mod later;
mod latest;
mod letters;
mod limit;
mod listening;
mod long_pieces;
mod lost_tables;
mod made;
mod memory;
mod missing_model;
mod model_by_model;
mod names;
mod ordered;
mod own;
mod pace;
mod page_before;
mod pages;
mod passages;
mod pausing;
mod placed_correction;
mod plain_text;
mod prepared;
mod provenance;
mod reading;
mod reasons;
mod recordings;
mod records;
mod region_readings;
mod regions;
mod requests;
mod rest;
mod snapshot;
mod sources;
mod spending;
mod streamed;
mod subtitles;
mod support;
mod turns;
mod unread;
mod untouched;
mod workflow;
mod youtube;

use support::*;
