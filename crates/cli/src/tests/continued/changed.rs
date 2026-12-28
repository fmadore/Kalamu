//! Whatever changes between the preview and the approval is shown before anything is made.

use super::*;

impl Desk {
    /// Approving what was `shown` makes nothing and shows the selection as it stands now.
    async fn shown_again(&mut self, shown: &Value, what: &str) -> Value {
        let (jobs, calls) = (self.jobs(), self.model.calls());
        let code = digest(shown);
        let out = self.path("results");
        let words = ["--approve", &code, "--leave-behind", "--out", &out];
        let (ended, lines) = self.go_on(&words).await;
        assert_eq!(ended.unwrap(), Code::Waiting, "{what}");
        assert_eq!(self.jobs(), jobs, "{what}: nothing is made");
        assert_eq!(self.model.calls(), calls, "{what}: nothing is sent");
        assert!(self.projects().handoffs(self.project).unwrap().is_empty());
        let now = lines.into_iter().next_back().unwrap();
        assert_eq!(now["event"], "selection_preview", "{what}");
        assert_ne!(digest(&now["preview"]), code, "{what}");
        now["preview"].clone()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_before_approval_is_shown_before_anything_is_made() {
    let mut d = Desk::new().await;
    let shown = d.shown(&[]).await;
    assert_eq!(
        digest(&d.shown(&[]).await),
        digest(&shown),
        "shown twice, it is the same selection"
    );

    // A text corrected in the review.
    d.correct("kept.png", "The strike of May 1932, corrected.");
    let now = d.shown_again(&shown, "a text corrected").await;
    assert_ne!(
        row(&now, "kept.png").outcome.input(),
        row(&shown, "kept.png").outcome.input()
    );

    // A decision given by hand.
    d.done(&["projects", "decide", PROJECT, "keep", "later.txt"])
        .await;
    let now = d.shown_again(&now, "a decision given").await;
    assert_eq!(becomes(&now, "later.txt"), "read_by_the_job");

    // A reading chosen.
    let first = d.readings[0].to_string();
    d.done(&[
        "projects",
        "prefer",
        PROJECT,
        "twice.png",
        "--task",
        "text-extraction",
        "--job",
        &first[..8],
    ])
    .await;
    let now = d.shown_again(&now, "a reading chosen").await;
    assert_eq!(becomes(&now, "twice.png"), "read_by_the_job");

    // The pipeline's prompt edited.
    std::fs::write(d.at("ask.md"), "Sum up the document in one line.").unwrap();
    let ask = d.path("ask.md");
    d.done(&["prompts", "edit", "Sum up", "--from", &ask]).await;
    let now = d.shown_again(&now, "the prompt edited").await;

    // A text file written over since it was added.
    std::fs::write(d.at("note.txt"), "Another text altogether.").unwrap();
    let now = d.shown_again(&now, "a file changed").await;
    assert_eq!(becomes(&now, "note.txt"), "cannot_be_read");

    // As it stands now, it goes on: with the text as it was corrected.
    let (job, _) = d.gone_on(&[]).await;
    assert_eq!(job.sources.len(), 4);
    assert_eq!(
        d.model.analysed(),
        [
            "A letter found later.",
            "The strike of May 1932, corrected.",
            "hand.png, reading 1",
            "twice.png, reading 1",
        ]
    );
}

/// The question is what the decisions are shown beside: another one, or none, is another
/// preview, and the same documents go on.
#[tokio::test(flavor = "multi_thread")]
async fn another_question_or_none_gives_the_same_documents() {
    let mut d = Desk::new().await;
    let shown = d.shown(&[]).await;
    let named = d.shown(&["--question", "SPEAK of a strike"]).await;
    assert_eq!(digest(&named), digest(&shown));
    let none = d.shown(&["--question", "none"]).await;
    assert_ne!(digest(&none), digest(&shown));
    assert!(none["question"].is_null());
    for (file, _) in PAGES {
        assert_eq!(becomes(&none, file), becomes(&shown, file), "{file}");
        assert_eq!(row(&none, file).asked, None, "{file}");
    }
}
