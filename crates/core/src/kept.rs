//! Projects kept on this computer (#282): the researcher's promise that a project's material
//! is read only by engines on this computer. Whether a set-up leaves the computer is asked of
//! its provider ([`crate::Provider::reach`]); which work touches a kept project is answered
//! here, from the projects as they stand when the work is asked for.
//!
//! A source is a kept project's when it is linked to one of its documents, or holds the same
//! bytes as one (the same file, wherever it lies and however the job was made). A document made
//! of several pictures is its pictures, each on its own and in any order; a subtitle file is also
//! the recording paired with it. The texts a kept project's dictionary had a model read are its
//! own too. Following a text frozen from an earlier result back to what it was read from is the
//! engine's, which holds the jobs.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Document, DocumentLink, JobId, Project, ProjectId, SourceId};

/// A project kept on this computer, as a refusal names it, and as the interface names it where
/// it offers only engines on this computer for a job's documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KeptProject {
    pub id: ProjectId,
    pub name: String,
}

/// Every project kept on this computer, with what tells its material: the job sources linked
/// to its documents, the contents of its documents' files and of the texts written of its
/// dictionary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptHere {
    projects: Vec<KeptProject>,
    links: HashMap<(JobId, SourceId), usize>,
    contents: HashMap<String, usize>,
    /// The texts written of the other projects' dictionaries, by content.
    summing_up: HashMap<String, ProjectId>,
}

impl KeptHere {
    /// Adds a project, with its documents and their links. A project not kept is left out.
    pub fn add(&mut self, project: &Project, documents: &[Document], links: &[DocumentLink]) {
        if project.kept_here.is_none() {
            return;
        }
        let at = self.projects.len();
        self.projects.push(KeptProject {
            id: project.id,
            name: project.name.clone(),
        });
        let mut ours = HashSet::new();
        for document in documents.iter().filter(|d| d.project_id == project.id) {
            ours.insert(document.id);
            let source = &document.source;
            let pictures = source.pages.iter().map(|page| &page.sha256);
            let recording = source.recording().map(|recording| &recording.sha256);
            let scan = source.scan().map(|scan| &scan.sha256);
            let scan_pages = source
                .scan()
                .into_iter()
                .flat_map(|scan| scan.pages.iter().map(|page| &page.sha256));
            for content in std::iter::once(&source.sha256)
                .chain(pictures)
                .chain(recording)
                .chain(scan)
                .chain(scan_pages)
            {
                if !content.is_empty() {
                    self.contents.entry(content.clone()).or_insert(at);
                }
            }
        }
        for link in links.iter().filter(|l| ours.contains(&l.document_id)) {
            self.links
                .entry((link.job_id, link.source_id))
                .or_insert(at);
        }
    }

    /// Adds the texts written of the projects' dictionaries for a model to compare their names,
    /// each with its project and the SHA-256 of its content, once every kept project is added. A
    /// kept project's are its own material, as its documents are. Another project's sum up its
    /// documents, one of which may be a kept project's too ([`Self::summing_up`]).
    pub fn add_dictionaries(&mut self, texts: impl IntoIterator<Item = (ProjectId, String)>) {
        for (project, sha256) in texts {
            match self.projects.iter().position(|p| p.id == project) {
                Some(at) => {
                    self.contents.entry(sha256).or_insert(at);
                }
                None => {
                    self.summing_up.entry(sha256).or_insert(project);
                }
            }
        }
    }

    /// No project is kept: nothing to refuse.
    pub fn is_empty(&self) -> bool {
        self.projects.is_empty()
    }

    /// Every project kept, in the order they were added.
    pub fn projects(&self) -> &[KeptProject] {
        &self.projects
    }

    /// The project `id`, when it is kept.
    pub fn project(&self, id: ProjectId) -> Option<&KeptProject> {
        self.projects.iter().find(|p| p.id == id)
    }

    /// The kept project a job's source is linked to a document of.
    pub fn linked(&self, job: JobId, source: SourceId) -> Option<&KeptProject> {
        self.links
            .get(&(job, source))
            .and_then(|&at| self.projects.get(at))
    }

    /// The kept project one of whose documents holds these bytes (`sha256` of a file, one of a
    /// document of pages included, of that document's list, of a YouTube video's id), or whose
    /// dictionary they are a text of.
    pub fn holding(&self, sha256: &str) -> Option<&KeptProject> {
        self.contents
            .get(sha256)
            .and_then(|&at| self.projects.get(at))
    }

    /// The project not kept whose dictionary these bytes are a text of: names read from its
    /// documents, each of which may be a document of a kept project too.
    pub fn summing_up(&self, sha256: &str) -> Option<ProjectId> {
        self.summing_up.get(sha256).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DocumentId, InputKind, PageFile, SourceFile, Timestamp};

    fn project(name: &str, kept: bool) -> Project {
        Project {
            id: ProjectId::new(),
            name: name.into(),
            description: String::new(),
            archived: false,
            source_defaults: Default::default(),
            kept_here: kept.then_some(Timestamp(1)),
            created_at: Timestamp(0),
            updated_at: Timestamp(0),
        }
    }

    fn document(project: &Project, sha256: &str) -> Document {
        Document {
            id: DocumentId::new(),
            project_id: project.id,
            title: "Interview".into(),
            source: SourceFile {
                id: SourceId::new(),
                path: "/a/interview.mp3".into(),
                file_name: "interview.mp3".into(),
                sha256: sha256.into(),
                size_bytes: 1,
                modified_ms: None,
                kind: InputKind::Audio,
                page_count: None,
                duration_ms: None,
                split_spreads: false,
                even_out_volume: false,
                dense_pages: None,
                title: None,
                derived_from: None,
                pages: Vec::new(),
                prepared: Vec::new(),
                origin_sha256: None,
                origin_path: None,
                chosen_pages: Vec::new(),
                imported: None,
                imported_ocr: None,
                read_as: None,
            },
            created_at: Timestamp(0),
            tags: Vec::new(),
            source_description: Default::default(),
            reference: None,
        }
    }

    #[test]
    fn a_kept_project_s_documents_are_told_by_link_and_by_content() {
        let kept = project("Interviews", true);
        let open = project("Newspapers", false);
        let mine = document(&kept, "aaa");
        let theirs = document(&open, "bbb");
        let (job, source) = (JobId::new(), SourceId::new());
        let link = DocumentLink {
            document_id: mine.id,
            job_id: job,
            source_id: source,
            linked_at: Timestamp(0),
        };
        let mut here = KeptHere::default();
        let documents = vec![mine.clone(), theirs.clone()];
        here.add(&kept, &documents, std::slice::from_ref(&link));
        here.add(&open, &documents, &[]);
        assert!(!here.is_empty());
        assert_eq!(
            here.linked(job, source).map(|p| p.name.as_str()),
            Some("Interviews")
        );
        assert_eq!(
            here.holding("aaa").map(|p| p.id),
            Some(kept.id),
            "the same bytes, however the job was made"
        );
        assert_eq!(here.holding("bbb"), None, "a project not kept");
        assert_eq!(here.linked(job, SourceId::new()), None);
        assert!(here.project(kept.id).is_some());
        assert!(here.project(open.id).is_none());
    }

    #[test]
    fn a_document_of_pages_is_told_by_each_of_its_pictures() {
        let kept = project("Letters", true);
        let mut letter = document(&kept, "the list of its pages");
        let page = |sha256: &str| PageFile {
            id: String::new(),
            path: "/a/1.jpg".into(),
            file_name: "1.jpg".into(),
            sha256: sha256.into(),
            size_bytes: 1,
            modified_ms: None,
            frames: 1,
            label: None,
            origin: None,
        };
        letter.source.pages = vec![page("one"), page("two"), page("")];
        let mut here = KeptHere::default();
        here.add(&kept, std::slice::from_ref(&letter), &[]);
        for held in ["the list of its pages", "one", "two"] {
            assert_eq!(here.holding(held).map(|p| p.id), Some(kept.id), "{held}");
        }
        assert_eq!(here.holding(""), None, "a picture not read yet is no one's");
    }

    #[test]
    fn a_kept_transcript_is_told_by_the_recording_paired_with_it() {
        let kept = project("Interviews", true);
        let mut transcript = document(&kept, "the subtitles");
        let recording = document(&kept, "the recording").source;
        transcript.source.imported = Some(Box::new(crate::ImportedTranscript {
            captions: crate::ImportedCaptions {
                format: crate::CaptionFormat::Srt,
                imported_at: Timestamp(0),
                cues: 1,
                start_ms: 0,
                end_ms: 1,
                language: None,
                names_read_as_speakers: Vec::new(),
                notes: Vec::new(),
            },
            recording: Some(Box::new(recording)),
        }));
        let mut here = KeptHere::default();
        here.add(&kept, &[transcript], &[]);
        for held in ["the subtitles", "the recording"] {
            assert_eq!(here.holding(held).map(|p| p.id), Some(kept.id), "{held}");
        }
    }

    /// A text written of a kept project's dictionary is that project's; one of another's names
    /// the project whose documents it sums up.
    #[test]
    fn a_dictionary_s_texts_are_told_by_the_project_they_were_written_of() {
        let kept = project("Interviews", true);
        let open = project("Newspapers", false);
        let mut here = KeptHere::default();
        here.add(&kept, &[], &[]);
        here.add_dictionaries([(kept.id, "names".into()), (open.id, "places".into())]);
        assert_eq!(here.holding("names").map(|p| p.id), Some(kept.id));
        assert_eq!(here.summing_up("names"), None);
        assert_eq!(here.holding("places"), None);
        assert_eq!(here.summing_up("places"), Some(open.id));
    }

    #[test]
    fn nothing_is_kept_when_no_project_is() {
        let open = project("Newspapers", false);
        let mut here = KeptHere::default();
        here.add(&open, &[document(&open, "bbb")], &[]);
        assert!(here.is_empty());
        assert_eq!(here.holding("bbb"), None);
    }
}
