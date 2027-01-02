//! `kalamu-cli projects concordance`, `quotation`, `check-draft` and `timeline` on a project
//! whose letter a stand-in read: everything is found in the text kept, nothing is sent, and the
//! tables and the report are written where they are asked for.

use kalamu_core::report::{Report, ReportLine, ReportSection};

use super::project_search::{Set, code, ok};
use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn a_projects_texts_are_read_as_a_whole_sending_nothing() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    s.letters(&shell).await;
    let read = s.calls();
    let written = |name: &str| s.f.data().parent().unwrap().join(name);
    let path = |name: &str| written(name).display().to_string();

    let (lines, counts) = (path("lines.xlsx"), path("counts.xlsx"));
    ok(
        &shell,
        &[
            "concordance",
            "letters",
            "mark*",
            "--context",
            "3",
            "--order",
            "before",
            "--export",
            &lines,
            "--export-counts",
            &counts,
        ],
    );
    let csv = std::fs::read_to_string(written("lines.csv")).unwrap();
    assert!(csv.contains("market") && csv.contains("of Kankan"), "{csv}");
    assert!(written("counts.csv").exists() && written("counts.xlsx").exists());
    ok(
        &shell,
        &[
            "concordance",
            "letters",
            "kankan",
            "market",
            "--near",
            "2",
            "--any-accent",
            "--old-spelling",
            "--review",
            "not-reviewed",
        ],
    );
    // A star alone is no word, and a tag nobody gave is not found.
    assert_eq!(code(&shell, &["concordance", "letters", "*"]), Code::Usage);
    assert_eq!(
        code(&shell, &["concordance", "letters", "market", "--tag", "x"]),
        Code::NotFound
    );

    ok(
        &shell,
        &["quotation", "letters", "a page about the town of Kankan"],
    );

    // A draft that quotes the letter with one word changed, and a line found nowhere.
    let draft = written("chapter.docx");
    let quoting = |text: &str| ReportLine::plain("", text);
    let bytes = kalamu_export::report_docx(&Report {
        title: "Chapter 2".into(),
        intro: Vec::new(),
        sections: vec![ReportSection {
            heading: "Trade".into(),
            lines: vec![
                quoting("They “read a page about the town of Kankan” (p. 1)."),
                quoting("“Nobody ever wrote these seven words anywhere”, they say."),
            ],
        }],
    })
    .unwrap();
    std::fs::write(&draft, &bytes).unwrap();
    let list = path("quotations.xlsx");
    ok(
        &shell,
        &[
            "check-draft",
            "letters",
            &draft.display().to_string(),
            "--export",
            &list,
        ],
    );
    let csv = std::fs::read_to_string(written("quotations.csv")).unwrap();
    assert!(
        csv.contains(",close,") && csv.contains(",not found,"),
        "{csv}"
    );
    assert!(written("quotations.docx").exists());
    // The same chapter written in LibreOffice.
    let odt = written("chapter.odt");
    let text = "They “read a page about the town of Kankan” (p. 1).";
    std::fs::write(&odt, kalamu_media::sample_odt(text, "Triaud, p. 23.")).unwrap();
    let list = path("of the odt.xlsx");
    let odt = odt.display().to_string();
    ok(&shell, &["check-draft", "letters", &odt, "--export", &list]);
    let csv = std::fs::read_to_string(written("of the odt.csv")).unwrap();
    assert!(csv.contains(",close,"), "{csv}");
    // The same chapter written in RTF.
    let rtf = written("chapter.rtf");
    std::fs::write(&rtf, kalamu_media::sample_rtf(text, "Triaud, p. 23.")).unwrap();
    let list = path("of the rtf.xlsx");
    let rtf = rtf.display().to_string();
    ok(&shell, &["check-draft", "letters", &rtf, "--export", &list]);
    let csv = std::fs::read_to_string(written("of the rtf.csv")).unwrap();
    assert!(csv.contains(",close,"), "{csv}");
    // The draft is only read, and what is no word processor's file is said to be none.
    assert_eq!(std::fs::read(&draft).unwrap(), bytes);
    assert_eq!(
        code(&shell, &["check-draft", "letters", &path("counts.csv")]),
        Code::Usage
    );

    ok(
        &shell,
        &["describe", "letters", "letter", "--set", "date=May 1957"],
    );
    ok(&shell, &["tag", "letters", "trade", "letter"]);
    let years = path("years.xlsx");
    ok(
        &shell,
        &[
            "timeline",
            "letters",
            "--tag",
            "trade",
            "--decades",
            "--export",
            &years,
        ],
    );
    let csv = std::fs::read_to_string(written("years.csv")).unwrap();
    assert!(csv.contains("1950"), "{csv}");
    ok(&shell, &["timeline", "letters"]);
    let too_many = ["--tag", "trade"].repeat(6);
    let mut args = vec!["timeline", "letters"];
    args.extend(too_many);
    assert_eq!(code(&shell, &args), Code::Usage);

    assert_eq!(s.calls(), read, "nothing is sent");
}
