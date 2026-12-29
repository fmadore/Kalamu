//! The table of a project's models as a file: a line for each model, prompt and set of options,
//! for a spreadsheet or a methods section.

use kalamu_core::export::{CsvCells, Table};
use kalamu_core::{LineBreaks, Task};

use super::{AskedWith, ModelScore, ModelScores, TaskScores};

const HEADINGS: [&str; 16] = [
    "task",
    "provider",
    "model",
    "prompt",
    "wording of the prompt since",
    "asked with",
    "pages checked",
    "characters wrong",
    "words wrong",
    "pages not compared",
    "cost (USD)",
    "cost of",
    "last used",
    "last job",
    "reads best",
    "on the same pages",
];

impl ModelScores {
    /// A line for each row of every task. Rates are shares of 1, taken over the pages checked;
    /// the last column sets the row beside each other that read some of the same.
    pub fn table(&self) -> Table {
        Table {
            headings: HEADINGS.map(String::from).to_vec(),
            rows: self.tasks.iter().flat_map(TaskScores::lines).collect(),
            cells: CsvCells::Guarded,
        }
    }
}

impl TaskScores {
    fn lines(&self) -> impl Iterator<Item = Vec<String>> {
        let said = |rate: Option<f64>| rate.map(|r| format!("{r:.4}")).unwrap_or_default();
        self.models.iter().map(move |m| {
            vec![
                self.task.as_str().to_string(),
                m.provider.to_string(),
                m.model.clone(),
                m.prompt.clone(),
                m.prompt_since.map(|t| t.utc_date()).unwrap_or_default(),
                m.asked_with.said(),
                m.checked.to_string(),
                said(m.cer),
                said(m.wer),
                m.unscored.to_string(),
                m.cost_usd.map(|c| format!("{c:.6}")).unwrap_or_default(),
                match self.task {
                    Task::AudioTranscription => "an hour".into(),
                    _ => "a page".into(),
                },
                m.last_used.utc_date(),
                m.last_job_name.clone(),
                if m.reads_best { "yes" } else { "" }.into(),
                self.beside(m),
            ]
        })
    }

    /// The row's rate beside that of every other on the pages both read.
    fn beside(&self, of: &ModelScore) -> String {
        let named = |id: &str| {
            let other = self.models.iter().find(|m| m.id == id);
            other.map_or_else(String::new, |m| {
                let with = m.asked_with.said();
                let with = if with.is_empty() {
                    with
                } else {
                    format!(" ({with})")
                };
                format!("{}{with}, {}", m.model, m.prompt)
            })
        };
        let pairs = self.same_pages.iter().filter_map(|pair| {
            let (own, other) = match (pair.fewer.id == of.id, pair.more.id == of.id) {
                (true, _) => (&pair.fewer, &pair.more),
                (_, true) => (&pair.more, &pair.fewer),
                _ => return None,
            };
            Some(format!(
                "{} pages: {:.4} beside {:.4} for {}",
                pair.pages,
                own.cer,
                other.cer,
                named(&other.id)
            ))
        });
        pairs.collect::<Vec<_>>().join("; ")
    }
}

impl AskedWith {
    /// The options in a few words, none for a model asked with its prompt alone.
    pub fn said(&self) -> String {
        let mut said = Vec::new();
        if let Some(level) = &self.reasoning {
            said.push(format!("reasoning {level}"));
        }
        if let Some(temperature) = self.temperature {
            said.push(format!("temperature {temperature}"));
        }
        match self.line_breaks {
            Some(LineBreaks::AsOnPage) => said.push("lines as on the page".into()),
            Some(LineBreaks::RunningText) => said.push("running text".into()),
            None => {}
        }
        for (asked, words) in [
            (self.several_pages, "several pages in one call"),
            (self.with_page, "with the page's image"),
            (self.names_given, "names given"),
            (self.speakers, "speakers"),
            (self.timestamps, "times"),
        ] {
            if asked {
                said.push(words.into());
            }
        }
        said.join(", ")
    }
}
