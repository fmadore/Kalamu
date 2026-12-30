//! A project's themes across its interviews, as both shells read them: the Case × Theme matrix
//! reconciled through the project's dictionary, and what a synthesis of one theme or the next
//! interview's brief sends, made from that matrix and what the researcher chose. The app's
//! commands and `kalamu-cli projects themes` build their requests here, so the same choices
//! make the same request, its cache key included, from either shell.

use kalamu_core::{ProjectId, ProviderId};
use kalamu_engine::{CrossPassage, NextInterviewRequest, ReadFrom, ThemeSynthesisRequest};
use kalamu_projects::{ThemeMatrix, ThemeRow};

use super::projects::NotRead;

/// The Case × Theme matrix over every document of `project`, each theme's spellings reconciled
/// through the dictionary's `themes` labels.
pub fn matrix(
    projects: &kalamu_projects::Projects,
    dictionary: &kalamu_dictionary::Dictionary,
    project: ProjectId,
) -> Result<ThemeMatrix, NotRead> {
    let labels = dictionary.label_map(project, "themes")?;
    Ok(projects.theme_matrix(project, &labels)?)
}

/// The matrix's theme named `asked`: by its exact name, as the app names it, else in any case
/// and without the spaces around it, as it may be typed.
pub fn row<'a>(matrix: &'a ThemeMatrix, asked: &str) -> Option<&'a ThemeRow> {
    matrix.themes.iter().find(|r| r.name == asked).or_else(|| {
        let wanted = asked.trim().to_lowercase();
        matrix
            .themes
            .iter()
            .find(|r| r.name.to_lowercase() == wanted)
    })
}

/// The language a synthesis or a brief is written in: the one asked, else the name of the
/// interface language that `interface` (Settings' `language`) gives on this computer, which is
/// what the app sends.
pub fn language(asked: Option<String>, interface: &str) -> String {
    asked
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| super::settings::interface_language_name(interface).to_string())
}

/// Every quotation of `row`, in the matrix's order, as a synthesis sends it: its document, its
/// speakers (several joined), its turn and the theme's description there.
pub fn passages(row: &ThemeRow) -> Vec<CrossPassage> {
    row.cells
        .values()
        .flat_map(|cell| cell.quotations.iter())
        .map(|q| CrossPassage {
            document_name: q.document_name.clone(),
            speaker: if q.speakers.is_empty() {
                q.speaker.clone()
            } else {
                Some(q.speakers.join(", "))
            },
            turn: Some(q.turn),
            quote: q.words.clone(),
            description: q.description.clone(),
        })
        .collect()
}

/// What synthesising `row` across interviews sends to `provider`'s `model`, written in
/// `language` (see [`language`]).
pub fn synthesis_request(
    project: ProjectId,
    row: &ThemeRow,
    language: String,
    provider: ProviderId,
    model: String,
    counter_reading: bool,
) -> ThemeSynthesisRequest {
    let read_from = row
        .cells
        .values()
        .flat_map(|cell| cell.quotations.iter())
        .map(|q| (q.job_id, q.source_id))
        .collect();
    ThemeSynthesisRequest {
        project_id: project,
        read_from: ReadFrom::Results(read_from),
        theme: row.name.clone(),
        passages: passages(row),
        language: Some(language),
        provider,
        model,
        counter_reading,
    }
}

/// What the researcher types for the next interview's brief beside what the matrix says.
pub struct BriefAsked {
    pub research_question: Option<String>,
    /// The interview guide, one line a topic; blank lines dropped.
    pub guide: Option<String>,
    /// The leads, each one or more lines, a lead a line; blank lines dropped.
    pub leads: Vec<String>,
    /// See [`language`].
    pub language: String,
    pub provider: ProviderId,
    pub model: String,
}

/// Spaces cut from the ends of what was typed, as the interface's `trim()` cuts them: Unicode's
/// spaces and line ends, and the byte-order mark, but not the next-line control (U+0085).
fn trimmed(text: &str) -> &str {
    text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// What was typed one item a line: each line trimmed, the blank ones dropped.
fn lines(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split('\n')
        .map(trimmed)
        .filter(|l| !l.is_empty())
        .map(String::from)
}

/// What the next interview's brief sends: the themes covered and in how many interviews, the
/// guide's themes no interview raised, in the order the *Themes* tab lists them, and what the
/// researcher typed.
pub fn brief_request(
    project: ProjectId,
    matrix: &ThemeMatrix,
    asked: BriefAsked,
) -> NextInterviewRequest {
    let guide = asked
        .guide
        .as_deref()
        .map(|g| lines(g).collect::<Vec<_>>())
        .filter(|l| !l.is_empty())
        .map(|l| l.join("\n"));
    let mut absent: Vec<String> = matrix.absent_guide_themes.keys().cloned().collect();
    absent.sort_by(|a, b| crate::collate::interface_order(a, b));
    let read_from = matrix
        .documents
        .iter()
        .filter_map(|d| Some((d.job_id?, d.source_id?)));
    NextInterviewRequest {
        project_id: project,
        read_from: ReadFrom::Results(read_from.collect()),
        research_question: asked
            .research_question
            .as_deref()
            .map(trimmed)
            .filter(|q| !q.is_empty())
            .map(String::from),
        guide,
        covered_themes: matrix
            .themes
            .iter()
            .map(|r| (r.name.clone(), r.document_count))
            .collect(),
        absent_guide_themes: absent,
        unexplored_leads: asked.leads.iter().flat_map(|l| lines(l)).collect(),
        language: Some(asked.language),
        provider: asked.provider,
        model: asked.model,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A matrix, what the researcher chose, and what the app's two panels built from them in
    /// TypeScript before the request was built here: `buildRequest` in
    /// `ThemeSynthesisPanel.svelte` and `NextInterviewBriefPanel.svelte`, run as they were.
    #[derive(serde::Deserialize)]
    struct Fixture {
        matrix: ThemeMatrix,
        asked: Asked,
        synthesis: serde_json::Value,
        brief: serde_json::Value,
    }

    #[derive(serde::Deserialize)]
    struct Asked {
        theme: String,
        provider: String,
        model: String,
        counter_reading: bool,
        research_question: String,
        guide: String,
        leads: String,
        interface_language: String,
    }

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!("fixtures/theme_requests.json")).unwrap()
    }

    /// The same choices make the request the app made before, word for word: the answers
    /// researchers already have are found again in the cache.
    #[test]
    fn the_requests_are_the_ones_the_app_built_before() {
        let f = fixture();
        let project = f.matrix.project_id;
        let language = language(None, &f.asked.interface_language);
        let synthesis = synthesis_request(
            project,
            row(&f.matrix, &f.asked.theme).unwrap(),
            language.clone(),
            ProviderId::new(&f.asked.provider),
            f.asked.model.clone(),
            f.asked.counter_reading,
        );
        assert_eq!(serde_json::to_value(&synthesis).unwrap(), f.synthesis);
        // What it was read from goes with it and is not written: each quotation's result.
        let ReadFrom::Results(read) = &synthesis.read_from else {
            panic!("{:?}", synthesis.read_from)
        };
        assert_eq!(read.len(), synthesis.passages.len());
        let brief = brief_request(
            project,
            &f.matrix,
            BriefAsked {
                research_question: Some(f.asked.research_question.clone()),
                guide: Some(f.asked.guide.clone()),
                leads: vec![f.asked.leads.clone()],
                language,
                provider: ProviderId::new(&f.asked.provider),
                model: f.asked.model.clone(),
            },
        );
        assert_eq!(serde_json::to_value(&brief).unwrap(), f.brief);
    }

    #[test]
    fn a_theme_is_found_by_its_name_then_in_any_case() {
        let f = fixture();
        assert!(row(&f.matrix, "Apprentissage et transmission").is_some());
        assert_eq!(
            row(&f.matrix, " apprentissage ET transmission ").map(|r| r.name.as_str()),
            Some("Apprentissage et transmission")
        );
        assert!(row(&f.matrix, "Commerce").is_none());
    }

    #[test]
    fn the_language_asked_wins_over_the_interfaces() {
        assert_eq!(language(Some(" Bambara ".into()), "fr"), "Bambara");
        assert_eq!(language(Some("  ".into()), "fr"), "Français");
        assert_eq!(language(None, "en"), "English");
    }

    /// What was typed is trimmed as the interface trimmed it.
    #[test]
    fn typed_text_is_trimmed_as_the_interface_trims_it() {
        assert_eq!(trimmed("\u{feff} Terre\u{a0}\r"), "Terre");
        assert_eq!(trimmed("\u{85}Terre"), "\u{85}Terre");
        assert_eq!(
            lines("a\r\n\n  b \n\t").collect::<Vec<_>>(),
            ["a".to_string(), "b".to_string()]
        );
    }
}
