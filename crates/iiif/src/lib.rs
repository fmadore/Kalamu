//! A volume read from a library's IIIF manifest address (#286)
//! ([decision](../../../docs/decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)).
//!
//! Two parts with one job, kept apart:
//!
//! - **Reading** a manifest ([`manifest::read`]): Presentation 2 and 3, a manifest or a
//!   collection of volumes, labels in several languages, a canvas's images, the Image API's
//!   service and what size it allows ([`image`]), the description it offers ([`described`]).
//!   Parsing only, no I/O, tested against recorded manifests in `fixtures/`.
//! - **Fetching** ([`fetch::Library`], [`volume`]): `https` only, never this computer or the
//!   local network ([`address`]), a few requests at a time, a wait when the server asks, sizes
//!   bounded, and each page kept in the data folder so a stopped fetch goes on where it was.
//!
//! The domain (`core`) only records where a page came from ([`kalamu_core::PageOrigin`]); the
//! engine makes the ordered document of the pages fetched, as of any images.

pub mod address;
pub mod described;
pub mod fetch;
pub mod image;
pub mod manifest;
pub mod text;
pub mod volume;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

pub use described::Offered;
pub use fetch::Library;
pub use image::ImageService;
pub use volume::{FetchPlan, FetchProgress, FetchReport, FetchedPage};

/// The most canvases a manifest may hold: past this it is not a volume Kalamu reads.
pub const MAX_CANVASES: usize = 10_000;

/// Above this many pages, the researcher confirms before anything is fetched.
pub const CONFIRM_ABOVE: usize = 300;

/// What a library's address gave: a volume's pages, or a collection of volumes to choose from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum LibraryRead {
    Volume(Volume),
    Collection(LibraryCollection),
}

/// A manifest read: the item's title, rights and description, and its pages in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Volume {
    /// The manifest's address, as Kalamu asked it.
    pub address: String,
    /// The Presentation API's version: 2 or 3.
    pub version: u8,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    pub rights: Rights,
    /// The manifest's own description, label and value, in its order.
    pub metadata: Vec<Pair>,
    /// What it offers for the source description, each value with where it came from.
    pub offered: Vec<Offered>,
    pub pages: Vec<Canvas>,
}

/// A collection: volumes (or further collections) to choose from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryCollection {
    pub address: String,
    pub version: u8,
    pub label: String,
    pub rights: Rights,
    pub parts: Vec<Part>,
}

/// A volume or collection a collection names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Part {
    pub label: String,
    pub address: String,
    /// A collection within the collection, rather than a volume.
    pub collection: bool,
}

/// A label and its value, as the manifest writes them in the language chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pair {
    pub label: String,
    pub value: String,
}

/// What the manifest says of its rights, shown before anything is fetched.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rights {
    /// The licence or rights statement's address (`rights` in version 3, `license` in 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub licence: Option<String>,
    /// The statement the library asks to be shown (`requiredStatement`, or `attribution`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub statement: Option<Pair>,
}

impl Rights {
    pub fn is_empty(&self) -> bool {
        self.licence.is_none() && self.statement.is_none()
    }
}

/// One page of a volume: a canvas, its label and the image painted on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Canvas {
    /// Its place in the manifest's order, from 1.
    pub index: u32,
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub height: Option<u32>,
    /// A small image's address, for the list of pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub thumbnail: Option<String>,
    /// The image read for the page; `None` when the canvas paints none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image: Option<PageImage>,
    /// How many images the canvas paints: more than one is a page in pieces, of which Kalamu
    /// fetches the one covering the canvas, or the first.
    pub images: u32,
}

/// The image painted on a canvas: a file at an address, a service that serves it at any size,
/// or both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PageImage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resource: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub service: Option<ImageService>,
}

/// Why a library's address or a page could not be read. Each has a stable [`code`](Self::code)
/// the interface words.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IiifError {
    #[error("Paste the address of a IIIF manifest")]
    AddressEmpty,
    #[error("This is not an address Kalamu can read")]
    AddressUnreadable,
    #[error("A library's address starts with https://")]
    AddressScheme,
    #[error("Leave the user name and password out of the address")]
    AddressCredentials,
    #[error("Kalamu asks only public addresses, never this computer or the local network")]
    AddressLocal,
    #[error("The library refused the request (HTTP {0})")]
    Refused(u16),
    #[error("Nothing is at this address any more (HTTP {0})")]
    NotFound(u16),
    #[error("The library's server failed (HTTP {0})")]
    Failed(u16),
    #[error("The library asked to wait longer than Kalamu waits; try again later")]
    Busy,
    #[error("The library could not be reached: {0}")]
    Unreachable(String),
    #[error("The answer is larger than Kalamu takes ({0} MB)")]
    TooLarge(u64),
    #[error("This address gives no IIIF manifest or collection")]
    NotAManifest,
    #[error("This manifest lists no page")]
    NoPages,
    #[error("This manifest lists {0} pages, more than Kalamu reads as one volume")]
    TooManyPages(usize),
    #[error("The library answered with something that is not an image ({0})")]
    NotAnImage(String),
    #[error("The page paints no image Kalamu can fetch")]
    NoImage,
    #[error("Stopped")]
    Stopped,
    #[error("The page could not be kept in the data folder: {0}")]
    Write(String),
}

impl IiifError {
    /// The id the interface looks the sentence up by.
    pub fn code(&self) -> &'static str {
        match self {
            Self::AddressEmpty => "library.address_empty",
            Self::AddressUnreadable => "library.address_unreadable",
            Self::AddressScheme => "library.address_scheme",
            Self::AddressCredentials => "library.address_credentials",
            Self::AddressLocal => "library.address_local",
            Self::Refused(_) => "library.refused",
            Self::NotFound(_) => "library.not_found",
            Self::Failed(_) => "library.failed",
            Self::Busy => "library.busy",
            Self::Unreachable(_) => "library.unreachable",
            Self::TooLarge(_) => "library.too_large",
            Self::NotAManifest => "library.not_a_manifest",
            Self::NoPages => "library.no_pages",
            Self::TooManyPages(_) => "library.too_many_pages",
            Self::NotAnImage(_) => "library.not_an_image",
            Self::NoImage => "library.no_image",
            Self::Stopped => "library.stopped",
            Self::Write(_) => "library.write_failed",
        }
    }

    /// The technical part the interface shows after its sentence, short and said once: the
    /// server's status (`HTTP 403`), the size, the type answered or the system's words; `None`
    /// where the sentence says it all. Never the whole message, which the sentence already
    /// words (rc1 showed *The library refused the request… (The library refused the request
    /// (HTTP 403))*).
    pub fn detail(&self) -> Option<String> {
        match self {
            Self::Refused(status) | Self::NotFound(status) | Self::Failed(status) => {
                Some(format!("HTTP {status}"))
            }
            Self::TooLarge(mb) => Some(format!("{mb} MB")),
            Self::TooManyPages(n) => Some(n.to_string()),
            Self::NotAnImage(kind) if !kind.is_empty() => Some(kind.clone()),
            Self::Unreachable(why) | Self::Write(why) => Some(why.clone()),
            _ => None,
        }
    }
}
