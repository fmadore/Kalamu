//! The requests that ask a model for merges: a field's rows, each with its spellings, the
//! documents naming it and the pairs kept apart, in one text or in overlapping groups of
//! consecutive rows when they are too many for one request, and then in smaller groups of rows
//! likely the same though far apart in the alphabet ([`crate::alike`]). Each group is a source
//! of an analysis job the engine runs as any other.

use std::collections::{BTreeSet, HashMap};

use kalamu_core::{
    CollectionId, DictionaryError, DocumentId, JobId, ProjectId, ProposalGroup, ProposalRequest,
    Timestamp,
};

use crate::{Dictionary, DictionaryRow, alike, folded};

/// What one request may hold at most, in tokens of input: two to three thousand rows. The models
/// of a company's service read far more, which leaves room for the instructions and the answer.
pub const INPUT_TOKENS: usize = 100_000;
/// A model that reads no more than this at once, as those on this computer, is asked about few
/// rows at a time, however many it could read.
const READS_LITTLE: u32 = 33_000;
/// What one request holds for it: eighty rows, or fewer with the titles of long-named documents.
/// Asked about 363 names at once, Gemma 4 E4B found 5 of the 102 pairs that were one person; about
/// eighty or forty, more than half.
const FEW_TOKENS: usize = 1_700;
/// What the instructions and the form of the answer take of what a model reads.
const INSTRUCTION_TOKENS: usize = 1_000;
/// The least one request is made to hold: a few rows compared with each other.
const LEAST_TOKENS: usize = 500;
/// Documents named for each row, as context.
const TITLES: usize = 3;

/// The groups a field's rows are sent in, ready to be written as a job's sources.
pub struct Prepared {
    pub namespace: String,
    /// What the researcher calls the field.
    pub label: String,
    pub rows: u32,
    pub groups: Vec<PreparedGroup>,
}

pub struct PreparedGroup {
    pub file_name: String,
    pub text: String,
    /// Each row's forms, in the order numbered in the text.
    pub rows: Vec<Vec<String>>,
}

/// What one request may hold for a model that reads `reads` tokens at once (`None` when the
/// catalogue does not say): [`INPUT_TOKENS`], or less for one that reads less. Half is left: names
/// hold up to a fifth more tokens than [`tokens`] counts, the pairs kept apart go after the rows,
/// and a model that reads little writes little, so its answer on rows that are mostly the same
/// names has to fit too. One that reads little ([`READS_LITTLE`]) is given [`FEW_TOKENS`].
pub(crate) fn budget(reads: Option<u32>) -> usize {
    let Some(reads) = reads else {
        return INPUT_TOKENS;
    };
    let room = (reads as usize).saturating_sub(INSTRUCTION_TOKENS) / 2;
    let most = match reads {
        ..=READS_LITTLE => FEW_TOKENS,
        _ => INPUT_TOKENS,
    };
    room.clamp(LEAST_TOKENS, most)
}

/// Roughly what a line costs in tokens, with a few for its reference: a token taken as three
/// characters in the Latin, Greek, Cyrillic, Hebrew and Arabic scripts, and as one in any other
/// (Ethiopic, N'Ko, Tifinagh, Chinese), which models cut nearly character by character. Measured
/// on lists of names with the tokenizers of Gemma 4, Qwen 3.5 and Ministral 3: 2.4 to 2.9
/// characters a token in the first, 0.7 to 1.7 in the others.
pub(crate) fn tokens(line: &str) -> usize {
    let thirds: usize = line.chars().map(|c| if wide(c) { 1 } else { 3 }).sum();
    thirds / 3 + 4
}

/// Whether `c` is of a script whose names hold several characters a token, or a sign any script
/// uses.
fn wide(c: char) -> bool {
    matches!(
        c,
        '\0'..='\u{06FF}'
            | '\u{0750}'..='\u{077F}'
            | '\u{08A0}'..='\u{08FF}'
            | '\u{1E00}'..='\u{2BFF}'
            | '\u{FB50}'..='\u{FEFF}'
    )
}

/// Groups of consecutive rows, each within `budget` tokens: every row is in one at least, and
/// each group shares a tenth of its rows with the next, so neighbours across a boundary are
/// compared. One group when everything fits.
pub(crate) fn windows(costs: &[usize], budget: usize) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let (mut end, mut sum) = (start, 0);
        while end < costs.len() && (end == start || sum + costs[end] <= budget) {
            sum += costs[end];
            end += 1;
        }
        out.push(start..end);
        if end >= costs.len() {
            return out;
        }
        start = (end - (end - start) / 10).max(start + 1);
    }
}

/// A row's line after its reference: its label, its other spellings and the documents naming
/// it.
fn row_line(
    row: &DictionaryRow,
    titles: &dyn Fn(&DictionaryRow) -> (Vec<String>, usize),
) -> String {
    let mut line = row.label.clone();
    let others: Vec<&str> = row
        .forms
        .iter()
        .map(|f| f.form.as_str())
        .filter(|f| *f != row.label)
        .collect();
    if !others.is_empty() {
        line.push_str(&format!(" | also written: {}", others.join("; ")));
    }
    let (named, count) = titles(row);
    if count > 0 {
        let more = count.saturating_sub(named.len());
        let quoted: Vec<String> = named.iter().map(|t| format!("\"{t}\"")).collect();
        line.push_str(&format!(
            " | named in {count} document{}: {}{}",
            if count == 1 { "" } else { "s" },
            quoted.join("; "),
            if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            }
        ));
    }
    line
}

/// A group's text: the field, each row numbered with its line, and the pairs kept apart.
fn group_text(field: &str, rows: &[&DictionaryRow], lines: &[String]) -> String {
    let mut text = format!("Field: {field}\n\nRows:\n");
    let number: HashMap<&str, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| (r.key.as_str(), i + 1))
        .collect();
    for (i, line) in lines.iter().enumerate() {
        text.push_str(&format!("R{}. {line}\n", i + 1));
    }
    let mut apart = BTreeSet::new();
    for row in rows {
        let Some(&a) = number.get(row.key.as_str()) else {
            continue;
        };
        for other in &row.apart {
            if let Some(&b) = number.get(other.as_str()) {
                apart.insert((a.min(b), a.max(b)));
            }
        }
    }
    if !apart.is_empty() {
        let pairs: Vec<String> = apart
            .iter()
            .map(|(a, b)| format!("R{a} and R{b}"))
            .collect();
        text.push_str(&format!(
            "\nKept apart by the researcher: {}.\n",
            pairs.join("; ")
        ));
    }
    text
}

impl Dictionary {
    /// One field's rows, in the project or a collection, as a model that reads `reads` tokens
    /// at once compares them (`None` when the catalogue does not say how many): all in one text
    /// when they fit in one request ([`budget`]), as they nearly always do for a company's
    /// service; otherwise in groups in alphabetical order with capitals and accents set aside,
    /// so variants that sort together are compared, neighbouring groups sharing a tenth of
    /// their rows; and then the rows that share words, initials or a sound though the alphabet
    /// set them apart, in groups of their own.
    pub fn prepare_proposals(
        &self,
        project: ProjectId,
        scope: Option<CollectionId>,
        namespace: &str,
        reads: Option<u32>,
    ) -> Result<Prepared, DictionaryError> {
        self.prepare_within(project, scope, namespace, budget(reads))
    }

    /// [`Self::prepare_proposals`] with requests of `budget` tokens.
    pub(crate) fn prepare_within(
        &self,
        project: ProjectId,
        scope: Option<CollectionId>,
        namespace: &str,
        budget: usize,
    ) -> Result<Prepared, DictionaryError> {
        let view = self.view(project, scope)?;
        let label = view
            .namespaces
            .iter()
            .find(|n| n.key == namespace)
            .map(|n| n.label.clone())
            .ok_or(DictionaryError::NothingToCompare)?;
        let mut rows: Vec<&DictionaryRow> = view
            .rows
            .iter()
            .filter(|r| r.namespace == namespace && !r.unseen)
            .collect();
        if rows.len() < 2 {
            return Err(DictionaryError::NothingToCompare);
        }
        rows.sort_by_cached_key(|r| (folded(&r.label), r.label.clone()));

        let gathered = self.gather(project, scope)?;
        let mut naming: HashMap<&str, BTreeSet<DocumentId>> = HashMap::new();
        for reading in &gathered.readings {
            for form in reading.fields.get(namespace).into_iter().flatten() {
                naming.entry(form).or_default().insert(reading.document);
            }
        }
        let titles = |row: &DictionaryRow| {
            let documents: BTreeSet<DocumentId> = row
                .forms
                .iter()
                .flat_map(|f| naming.get(f.form.as_str()).into_iter().flatten().copied())
                .collect();
            let mut named: Vec<String> = documents
                .iter()
                .filter_map(|d| gathered.titles.get(d).cloned())
                .collect();
            named.sort();
            named.truncate(TITLES);
            (named, documents.len())
        };

        let lines: Vec<String> = rows.iter().map(|r| row_line(r, &titles)).collect();
        let costs: Vec<usize> = lines.iter().map(|l| tokens(l)).collect();
        let ranges = windows(&costs, budget);
        let forms: Vec<Vec<&str>> = rows
            .iter()
            .map(|r| r.forms.iter().map(|f| f.form.as_str()).collect())
            .collect();
        let position: HashMap<&str, usize> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| (r.key.as_str(), i))
            .collect();
        let apart: BTreeSet<(usize, usize)> = rows
            .iter()
            .enumerate()
            .flat_map(|(a, r)| {
                r.apart
                    .iter()
                    .filter_map(|k| position.get(k.as_str()))
                    .map(move |&b| (a.min(b), a.max(b)))
            })
            .collect();
        let far = alike::groups(&forms, &apart, &ranges, &costs, budget);
        let count = ranges.len();
        let sent = |slice: &[&DictionaryRow]| -> Vec<Vec<String>> {
            slice
                .iter()
                .map(|r| r.forms.iter().map(|f| f.form.clone()).collect())
                .collect()
        };
        let mut groups: Vec<PreparedGroup> = ranges
            .into_iter()
            .enumerate()
            .map(|(i, range)| {
                let slice = &rows[range.clone()];
                PreparedGroup {
                    file_name: if count == 1 {
                        format!("{namespace}.txt")
                    } else {
                        format!("{namespace}-{}-of-{count}.txt", i + 1)
                    },
                    text: group_text(&label, slice, &lines[range]),
                    rows: sent(slice),
                }
            })
            .collect();
        let extra = far.len();
        groups.extend(far.into_iter().enumerate().map(|(i, indices)| {
            let slice: Vec<&DictionaryRow> = indices.iter().map(|&r| rows[r]).collect();
            let picked: Vec<String> = indices.iter().map(|&r| lines[r].clone()).collect();
            PreparedGroup {
                file_name: format!("{namespace}-alike-{}-of-{extra}.txt", i + 1),
                text: group_text(&label, &slice, &picked),
                rows: sent(&slice),
            }
        }));
        Ok(Prepared {
            namespace: namespace.to_string(),
            label,
            rows: rows.len() as u32,
            groups,
        })
    }

    /// Keeps a request once its job is made, with the groups as sent (by the SHA-256 of their
    /// text, which is the job's source).
    pub fn record_request(
        &self,
        project: ProjectId,
        scope: Option<CollectionId>,
        prepared: &Prepared,
        job_id: JobId,
        sha256: &[String],
    ) -> Result<ProposalRequest, DictionaryError> {
        self.check_project(project)?;
        let request = ProposalRequest {
            id: ProposalRequest::new_id(),
            project_id: project,
            namespace: prepared.namespace.clone(),
            collection: scope,
            job_id,
            groups: prepared
                .groups
                .iter()
                .zip(sha256)
                .map(|(g, sha)| ProposalGroup {
                    sha256: sha.clone(),
                    rows: g.rows.clone(),
                })
                .collect(),
            rows: prepared.rows,
            created_at: Timestamp::now(),
        };
        self.store.put_request(&request)?;
        Ok(request)
    }
}
