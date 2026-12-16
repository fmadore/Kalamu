//! A project's themes across its interviews, as both shells read them: the Case × Theme matrix
//! reconciled through the project's dictionary, and what a synthesis of one theme or the next
//! interview's brief sends, made from that matrix.

use kalamu_core::{ProjectId, ProviderId};
use kalamu_engine::{CrossPassage, NextInterviewRequest, ThemeSynthesisRequest};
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

/// What synthesising `row` across interviews sends to `provider`'s `model`.
pub fn synthesis_request(
    project: ProjectId,
    row: &ThemeRow,
    language: Option<String>,
    provider: ProviderId,
    model: String,
    counter_reading: bool,
) -> ThemeSynthesisRequest {
    ThemeSynthesisRequest {
        project_id: project,
        theme: row.name.clone(),
        passages: passages(row),
        language,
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
    pub leads: Vec<String>,
    pub language: Option<String>,
    pub provider: ProviderId,
    pub model: String,
}

/// What the next interview's brief sends: the themes covered and in how many interviews, the
/// guide's themes no interview raised, and what the researcher typed.
pub fn brief_request(
    project: ProjectId,
    matrix: &ThemeMatrix,
    asked: BriefAsked,
) -> NextInterviewRequest {
    let lines = |text: &str| -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect()
    };
    let guide = asked
        .guide
        .as_deref()
        .map(lines)
        .filter(|l| !l.is_empty())
        .map(|l| l.join("\n"));
    NextInterviewRequest {
        project_id: project,
        research_question: asked
            .research_question
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty()),
        guide,
        covered_themes: matrix
            .themes
            .iter()
            .map(|r| (r.name.clone(), r.document_count))
            .collect(),
        absent_guide_themes: matrix.absent_guide_themes.keys().cloned().collect(),
        unexplored_leads: asked
            .leads
            .iter()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        language: asked.language,
        provider: asked.provider,
        model: asked.model,
    }
}
