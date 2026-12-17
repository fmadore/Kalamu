//! Researcher analytic memos and fieldnotes: attached to a document, a reconciled theme,
//! or a specific verified quotation, and exported cleanly to Markdown.

use std::collections::HashMap;
use std::fmt::Write as _;

use kalamu_core::{DocumentId, Memo, MemoId, MemoTarget, ProjectError, ProjectId, Timestamp};

use crate::{Projects, missing};

impl Projects {
    /// Lists a project's analytic memos (all of them, or only those for `target`), newest
    /// updated first.
    pub fn memos(
        &self,
        project: ProjectId,
        target: Option<&MemoTarget>,
    ) -> Result<Vec<Memo>, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let memos = self.store.memos(project)?;
        Ok(match target {
            Some(wanted) => memos.into_iter().filter(|m| &m.target == wanted).collect(),
            None => memos,
        })
    }

    /// Creates or updates a researcher analytic memo on `project`, returning the stored record.
    pub fn save_memo(
        &self,
        project: ProjectId,
        target: MemoTarget,
        title: &str,
        body: &str,
        id: Option<MemoId>,
    ) -> Result<Memo, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let body = body.trim();
        if body.is_empty() {
            return Err(ProjectError::Elsewhere("The memo is empty".into()));
        }
        let now = Timestamp::now();
        let existing = match id {
            Some(existing_id) => self
                .store
                .memos(project)?
                .into_iter()
                .find(|m| m.id == existing_id),
            None => None,
        };
        let memo = Memo {
            id: id.unwrap_or_default(),
            project_id: project,
            target,
            title: title.trim().to_string(),
            body: body.to_string(),
            created_at: existing.map_or(now, |m| m.created_at),
            updated_at: now,
        };
        self.store.put_memo(&memo)?;
        self.touch(project)?;
        Ok(memo)
    }

    /// Deletes an analytic memo belonging to `project`.
    pub fn delete_memo(&self, project: ProjectId, id: MemoId) -> Result<(), ProjectError> {
        self.store.project(project).map_err(missing)?;
        let exists = self.store.memos(project)?.iter().any(|m| m.id == id);
        if !exists {
            return Err(ProjectError::NotFound);
        }
        self.store.delete_memo(id)?;
        self.touch(project)
    }

    /// Every memo of `project` as Markdown ([`memos_markdown`]), each document's named by its
    /// title: what the app's export and the command line's write.
    pub fn memos_export(&self, project: ProjectId) -> Result<String, ProjectError> {
        let name = self.store.project(project).map_err(missing)?.name;
        let memos = self.memos(project, None)?;
        let titles: HashMap<DocumentId, String> = self
            .store
            .documents(project)?
            .into_iter()
            .map(|d| (d.id, d.title))
            .collect();
        Ok(memos_markdown(&name, &memos, &titles))
    }
}

/// Renders a project's analytic memos as clean Markdown grouped by attachment kind.
pub fn memos_markdown(
    project_name: &str,
    memos: &[Memo],
    document_titles: &HashMap<DocumentId, String>,
) -> String {
    let mut out = format!("# {project_name} — Analytic Memos\n\n");
    if memos.is_empty() {
        out.push_str("_No analytic memos yet._\n");
        return out;
    }
    for memo in memos {
        let heading = match &memo.target {
            MemoTarget::Document { document_id } => {
                let doc = document_titles
                    .get(document_id)
                    .map(String::as_str)
                    .unwrap_or("Document");
                format!("Document: {doc}")
            }
            MemoTarget::Theme { theme } => format!("Theme: {theme}"),
            MemoTarget::Quotation { anchor, .. } => {
                format!(
                    "Quotation (part {}, {}..{})",
                    anchor.part, anchor.start, anchor.end
                )
            }
            MemoTarget::Job { .. } => "Job".to_string(),
        };
        if memo.title.is_empty() {
            let _ = writeln!(out, "## {heading}\n");
        } else {
            let _ = writeln!(out, "## {} ({heading})\n", memo.title);
        }
        let _ = writeln!(out, "{}\n", memo.body);
    }
    out
}
