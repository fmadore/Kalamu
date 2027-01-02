//! A researcher's own draft, written in Word or LibreOffice, as Kalamu reads it to check its
//! quotations (#478): its paragraphs and its notes, with what tells a quotation from the rest.
//! Read, never changed.

/// The extensions of the files a draft may be, lowercase: what `kalamu-media` reads as one, and
/// what the interface's file picker offers (`coreLists.json`).
pub const EXTENSIONS: &[&str] = &["docx", "odt", "rtf"];

/// A draft's text, in the order it is read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Draft {
    pub paragraphs: Vec<DraftParagraph>,
    /// Its footnotes, then its endnotes, each in the order the text calls them.
    pub notes: Vec<DraftNote>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DraftParagraph {
    pub text: String,
    /// Written in a style for quotations.
    pub quotation: bool,
    pub heading: bool,
    /// An entry of a bibliography, by its style.
    pub bibliography: bool,
    pub list: bool,
    /// Set in from the left margin, more than the text around it.
    pub indented: bool,
    /// The notes called in it: where, in characters, and which of [`Draft::notes`].
    pub calls: Vec<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DraftNote {
    /// Its number among the footnotes, or among the endnotes.
    pub number: u32,
    pub endnote: bool,
    pub paragraphs: Vec<DraftParagraph>,
}
