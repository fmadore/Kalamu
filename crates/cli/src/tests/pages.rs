//! Every page of a job turned and its double pages split from the command line (#607): what a
//! sideways open book needs before it is read, kept with the photograph once a job is made of
//! it, and only then.

use kalamu_core::{Preparation, SourceFile};
use serde_json::Value;

use super::job_commands::Desk;
use super::*;
use crate::Command;

/// A blank photograph `w` × `h` among the scans, unlike any other.
fn photo(d: &Desk, name: &str, (w, h): (u32, u32)) -> PathBuf {
    let folder = d.f.dir.path().join("photos");
    std::fs::create_dir_all(&folder).unwrap();
    let mut img = image::RgbImage::new(w, h);
    let mark = name.bytes().fold(1u8, |a, b| a.wrapping_mul(31) ^ b);
    img.put_pixel(0, 0, image::Rgb([mark, 1, 2]));
    let path = folder.join(name);
    image::DynamicImage::ImageRgb8(img).save(&path).unwrap();
    path
}

/// `run -p Letters --out RESULTS` and `words`: how it ended, and its lines.
async fn run(
    d: &Desk,
    shell: &Shell,
    words: &[&str],
    files: &[&Path],
) -> (Result<Code, CliError>, Vec<Value>) {
    let results = d.f.results().display().to_string();
    let files: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    let line = ["--json", "run", "--out", &results];
    let typed = line.iter().chain(words).copied();
    let cli = command_line(typed.chain(files.iter().map(String::as_str)))
        .unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    let out = cli.out();
    let Command::Run(args) = cli.command else {
        panic!("not a run");
    };
    printed(commands::run(shell, args.asked().unwrap(), out)).await
}

/// What Kalamu remembers of the photograph at `path`, as a job made now would read it.
fn remembered(shell: &Shell, path: &Path) -> Option<Preparation> {
    let (source, _) = shell.engine.inspect(&[path]).pop().unwrap().unwrap();
    source.preparation(1).copied()
}

fn turned(turns: u8, fold: Option<u16>) -> Preparation {
    Preparation {
        turns,
        fold,
        ..Preparation::default()
    }
}

/// The lines of `event`.
fn lines_of<'a>(lines: &'a [Value], event: &str) -> Vec<&'a Value> {
    lines.iter().filter(|l| l["event"] == event).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sideways_open_book_is_turned_and_split_before_it_is_read() {
    let d = Desk::new();
    let shell = d.shell();
    let book = photo(&d, "book.png", (1_200, 1_600));
    let single = photo(&d, "single.png", (1_600, 1_200));
    let words = [
        "-p",
        "Letters",
        "--turn",
        "90",
        "--split-double-pages",
        "--fold",
        "48.5",
    ];

    // Priced as it would be read, and nothing changed: no job was made of them.
    let (ended, lines) = run(
        &d,
        &shell,
        &[&words[..], &["--dry-run"]].concat(),
        &[&book, &single],
    )
    .await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(
        lines_of(&lines, "estimate")[0]["estimate"]["rows"][0]["pages"],
        3
    );
    assert_eq!((remembered(&shell, &book), d.calls()), (None, 0));

    let (ended, lines) = run(&d, &shell, &words, &[&book, &single]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let prepared = lines_of(&lines, "pages_prepared");
    let said = |i: usize| {
        (
            prepared[i]["file"].as_str().unwrap(),
            prepared[i]["turn"].as_u64().unwrap(),
            prepared[i]["split"].as_array().unwrap().len(),
        )
    };
    assert_eq!(
        (said(0), said(1)),
        (("book.png", 90, 1), ("single.png", 90, 0))
    );
    // Upright and split, the book is no double page any more.
    let kinds: Vec<_> = lines_of(&lines, "warning")
        .iter()
        .map(|l| l["warning"]["kind"]["kind"].clone())
        .collect();
    assert!(!kinds.contains(&"double_page_spread".into()), "{kinds:?}");
    assert_eq!(d.calls(), 3, "the book's two pages and the single one");
    let job = d.job(&shell);
    let read = |source: &SourceFile| source.preparation(1).copied();
    assert_eq!(read(&job.sources[0]), Some(turned(1, Some(4_850))));
    assert_eq!(read(&job.sources[1]), Some(turned(1, None)));

    // Remembered with the photograph, as *Keep* remembers it: the next job needs no words.
    assert_eq!(remembered(&shell, &book), Some(turned(1, Some(4_850))));
    let (ended, _) = run(&d, &shell, &["-p", "Letters"], &[&book]).await;
    assert_eq!((ended.unwrap(), d.calls()), (Code::Done, 3), "nothing new");
    // Turned by mistake, it is put back.
    let (ended, _) = run(&d, &shell, &["-p", "Letters", "--turn", "0"], &[&book]).await;
    assert_eq!((ended.unwrap(), d.calls()), (Code::Done, 4));
    assert_eq!(remembered(&shell, &book), None);
}

/// Refused, a run leaves the photographs as they were.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_that_is_refused_changes_no_photograph() {
    let d = Desk::new();
    std::fs::write(d.f.data().join("settings.json"), "{}").unwrap();
    let shell = d.shell();
    let book = photo(&d, "book.png", (1_200, 1_600));
    let (source, _) = shell.engine.inspect(&[&book]).pop().unwrap().unwrap();
    let own = Preparation {
        crop: Some([500, 0, 10_000, 10_000]),
        ..turned(2, None)
    };
    shell.engine.save_preparation(&source, 1, own).unwrap();

    let words = ["-p", "Letters", "--turn", "90", "--split-double-pages"];
    let (refused, _) = run(&d, &shell, &words, &[&book]).await;
    assert_eq!(refused.unwrap_err().code(), Code::Consent);
    assert_eq!(remembered(&shell, &book), Some(own));

    // With a PDF, whose pages cannot be turned, neither is read; its double pages are split.
    let pdf = d.f.dir.path().join("spread.pdf");
    std::fs::write(&pdf, kalamu_media::sample_pdf(&[(1190.0, 842.0)], false)).unwrap();
    let send = [&words[..], &["-y"]].concat();
    let (refused, _) = run(&d, &shell, &send, &[&book, &pdf]).await;
    let refused = refused.unwrap_err();
    assert!(refused.to_string().contains("spread.pdf"), "{refused}");
    assert!(refused.to_string().contains("a PDF's"), "{refused}");
    assert_eq!(remembered(&shell, &book), Some(own));
    assert!(shell.engine.jobs().unwrap().is_empty() && d.calls() == 0);
    let (ended, _) = run(
        &d,
        &shell,
        &["-p", "Letters", "-y", "--split-double-pages"],
        &[&pdf],
    )
    .await;
    assert_eq!((ended.unwrap(), d.calls()), (Code::Done, 2));
    assert!(d.job(&shell).sources[0].split_spreads);
}

/// In a folder read as scans land in it, a PDF that cannot be turned does not keep the images
/// from being.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_file_that_cannot_be_turned_leaves_the_others_to_be() {
    let d = Desk::new();
    let shell = d.shell();
    let book = photo(&d, "book.png", (1_200, 1_600));
    let folder = book.parent().unwrap();
    std::fs::copy(d.f.letter(), folder.join("letter.pdf")).unwrap();
    let words = ["-p", "Letters", "--only-new", "--turn", "270"];
    let (ended, lines) = run(&d, &shell, &words, &[folder]).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    assert_eq!(lines_of(&lines, "not_read")[0]["file"], "letter.pdf");
    assert_eq!(d.calls(), 1);
    assert_eq!(remembered(&shell, &book), Some(turned(3, None)));
}

/// The images made one document are each turned and split as they are.
#[tokio::test(flavor = "multi_thread")]
async fn the_images_of_one_document_are_split_too() {
    let d = Desk::new();
    let shell = d.shell();
    let files = [
        photo(&d, "p1.png", (1_600, 1_200)),
        photo(&d, "p2.png", (1_200, 1_600)),
    ];
    let words = ["-p", "Letters", "--as-one-document", "--split-double-pages"];
    let (ended, _) = run(&d, &shell, &words, &[&files[0], &files[1]]).await;
    assert_eq!((ended.unwrap(), d.calls()), (Code::Done, 3));
    let job = d.job(&shell);
    assert_eq!(job.sources.len(), 1);
    assert!(job.sources[0].split_spreads);
    assert_eq!(remembered(&shell, &files[0]), None, "for this job only");
}

/// A job with no use for what is asked says so, before anything is made or changed.
#[tokio::test(flavor = "multi_thread")]
async fn a_job_that_reads_no_images_or_no_pages_has_no_use_for_them() {
    let d = Desk::new();
    let shell = d.shell();
    let book = photo(&d, "book.png", (1_600, 1_200));
    let analysis = ["--task", "analysis", "--format", "txt"];
    let split = [&analysis[..], &["--split-double-pages"]].concat();
    let (refused, _) = run(&d, &shell, &split, &[&book]).await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(refused.to_string().contains("page by page"), "{refused}");
    // An analysis reads a photograph whole, turned all the same.
    let turn = [&analysis[..], &["--turn", "180", "--dry-run"]].concat();
    let (ended, _) = run(&d, &shell, &turn, &[&book]).await;
    assert_eq!(ended.unwrap(), Code::Done);

    let text = d.f.dir.path().join("letter.txt");
    std::fs::write(&text, "Un mot.").unwrap();
    let words = ["--task", "text_correction", "--turn", "90"];
    let (refused, _) = run(&d, &shell, &words, &[&text]).await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(refused.to_string().contains("no images"), "{refused}");
    assert_eq!(remembered(&shell, &book), None);
    assert!(shell.engine.jobs().unwrap().is_empty() && d.calls() == 0);
}

/// Only what a page can be is taken, and a fold only with what splits pages.
#[test]
fn turns_and_folds_that_cannot_be_are_refused() {
    let parsed = |words: &[&str]| {
        command_line(["run", "a.png", "-p", "Letters"].iter().chain(words))
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    for good in [
        &["--turn", "0"][..],
        &["--split-double-pages", "--fold", "5"],
        &["--split-double-pages", "--fold", "52.25%"],
    ] {
        assert_eq!(parsed(good), Ok(()));
    }
    for (bad, why) in [
        (&["--turn", "45"][..], "0, 90, 180, 270"),
        (&["--fold", "48"], "--split-double-pages"),
        (&["--split-double-pages", "--fold", "4"], "between 5 and 95"),
        (
            &["--split-double-pages", "--fold", "NaN"],
            "between 5 and 95",
        ),
        (&["--split-double-pages", "--fold", "half"], "such as 48.5"),
    ] {
        let refused = parsed(bad).unwrap_err();
        assert!(refused.contains(why), "{bad:?}: {refused}");
    }
}

/// What a person reads of a job of `file` priced with `words`, not started.
async fn told(shell: &Shell, file: &Path, words: &[&str]) -> String {
    let file = file.display().to_string();
    let line = ["run", "-p", "Letters", "--dry-run", &file];
    let typed = line.iter().chain(words);
    let Command::Run(args) = command_line(typed).unwrap().command else {
        panic!("not a run");
    };
    let (ended, said) = said_by(commands::run(shell, args.asked().unwrap(), Out::default())).await;
    ended.unwrap();
    said
}

/// How `work` ended, and the lines a person reads of it.
async fn said_by<T>(work: impl Future<Output = T>) -> (T, String) {
    use crate::session::{Answers, OUTPUT_QUEUE, ServerMsg, Session, scope};
    use std::sync::mpsc;
    let (tx, lines) = mpsc::sync_channel(OUTPUT_QUEUE);
    let (_terminal, cancel) = tokio::sync::watch::channel(0);
    let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
    let session = Session::new(tx, answers, cancel, PathBuf::new(), false, false);
    let ended = scope(Arc::new(session), work).await;
    let said = lines
        .try_iter()
        .filter_map(|message| match message {
            ServerMsg::Stdout { line } => Some(line),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    (ended, said)
}

/// A person is told what was done to the pages, or that a double page can be read as two.
#[tokio::test(flavor = "multi_thread")]
async fn a_person_is_told_what_was_done_to_the_pages() {
    let d = Desk::new();
    let shell = d.shell();
    let book = photo(&d, "book.png", (1_600, 1_200));
    let said = async |words: &[&str]| told(&shell, &book, words).await;
    let plain = said(&[]).await;
    assert!(plain.contains("warning, double page spread"), "{plain}");
    assert!(plain.contains("--split-double-pages reads each"), "{plain}");
    let split = said(&["--split-double-pages"]).await;
    assert!(
        split.contains("Pages: 1 double page(s) read as two."),
        "{split}"
    );
    assert!(!split.contains("double page spread"), "{split}");
    let both = said(&["--split-double-pages", "--turn", "270"]).await;
    assert!(
        both.contains("Pages: 1 turned 270° clockwise, no double page to split."),
        "{both}"
    );
    let back = said(&["--turn", "0"]).await;
    assert!(back.contains("Pages: 1 as photographed."), "{back}");
}

/// The sample page's lines of print, lying on their side.
fn on_its_side() -> image::GrayImage {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/bulletin-page.jpg");
    let page = image::open(sample).unwrap().into_luma8();
    let part = image::imageops::crop_imm(&page, 150, 300, 800, 900).to_image();
    image::imageops::rotate90(&part)
}

/// Pages lying on their side are named, with what turns each kind of file, for a job that looks
/// at them; once they are turned nothing is left to say.
#[tokio::test(flavor = "multi_thread")]
async fn pages_on_their_side_are_named_with_what_turns_them() {
    let d = Desk::new();
    let shell = d.shell();
    let letter = d.f.dir.path().join("letter.png");
    on_its_side().save(&letter).unwrap();
    let blank = image::GrayImage::from_pixel(800, 900, image::Luma([230]));
    let letters = d.f.dir.path().join("letters.pdf");
    let pages = [(blank, 0), (on_its_side(), 0), (on_its_side(), 270)];
    std::fs::write(&letters, kalamu_media::scanned_pdf(&pages)).unwrap();

    let words = ["-p", "Letters", "--dry-run"];
    let (ended, lines) = run(&d, &shell, &words, &[&letter, &letters]).await;
    ended.unwrap();
    let said: Vec<_> = lines_of(&lines, "warning")
        .into_iter()
        .filter(|l| l["warning"]["kind"] == "sideways")
        .map(|l| (l["file"].as_str().unwrap(), &l["warning"]["pages"]))
        .collect();
    let (one, two) = (serde_json::json!([1]), serde_json::json!([2]));
    assert_eq!(said, [("letter.png", &one), ("letters.pdf", &two)]);

    let image = told(&shell, &letter, &[]).await;
    assert!(
        image.contains("letter.png: warning, sideways (page 1)"),
        "{image}"
    );
    assert!(image.contains("--turn 90 or --turn 270"), "{image}");
    assert!(!image.contains("PDF editor"), "{image}");
    let pdf = told(&shell, &letters, &[]).await;
    assert!(
        pdf.contains("letters.pdf: warning, sideways (page 2)"),
        "{pdf}"
    );
    assert!(
        pdf.contains("PDF editor") && !pdf.contains("--turn"),
        "{pdf}"
    );
    let turned = told(&shell, &letter, &["--turn", "270"]).await;
    assert!(!turned.contains("ideways"), "{turned}");

    // A translation reads the PDF's text, not its pages.
    let (source, _) = shell.engine.inspect(&[&letters]).remove(0).unwrap();
    let of = |task| {
        let pages = crate::commands::Pages::default();
        let (engine, source) = (&shell.engine, source.clone());
        async move { pages.of(engine, task).sides(&[source], OUT) }
    };
    let (_, extraction) = printed(of(Task::TextExtraction)).await;
    let (_, translation) = printed(of(Task::Translation)).await;
    assert_eq!((extraction.len(), translation.len()), (1, 0));
}

/// What a word processor's file holds beside its words is said, counted, as the file is read.
#[tokio::test(flavor = "multi_thread")]
async fn what_is_not_read_of_a_libreoffice_file_is_said() {
    let d = Desk::new();
    let shell = d.shell();
    let interview = d.f.dir.path().join("interview.odt");
    let bytes = kalamu_media::sample_odt("We left early for the market.", "Kankan, 1987.");
    std::fs::write(&interview, bytes).unwrap();
    let read = async |out| {
        let (engine, task) = (&shell.engine, Task::Translation);
        let asked = crate::commands::Pages::default();
        commands::inspect(
            engine,
            std::slice::from_ref(&interview),
            task,
            &mut asked.of(engine, task),
            out,
        )
    };
    let (sources, said) = said_by(read(Out::default())).await;
    assert_eq!(sources.unwrap().len(), 1);
    assert_eq!(
        said,
        "interview.odt: warning, only words (1 picture(s) and 1 comment(s) not read)"
    );
    let (_, lines) = printed(read(OUT)).await;
    assert_eq!(
        lines[0]["warning"],
        serde_json::json!({ "source_id": lines[0]["warning"]["source_id"], "kind": "only_words",
                            "pictures": 1, "comments": 1 })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_not_read_of_rtf_epub_and_html_files_is_said() {
    let d = Desk::new();
    let shell = d.shell();
    let files = [
        (
            "interview.rtf",
            kalamu_media::sample_rtf("We left early for the market.", "Kankan, 1987."),
            1u32,
            1u32,
        ),
        (
            "book.epub",
            kalamu_media::sample_epub(&[(
                "Introduction",
                r#"<p>We left early.</p><img src="map.png" alt="Map"/>"#,
            )]),
            1,
            0,
        ),
        (
            "article.html",
            kalamu_media::sample_html("Article", &["We left early."]),
            1,
            0,
        ),
    ];
    for (name, bytes, pictures, comments) in files {
        let path = d.f.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        let (engine, task) = (&shell.engine, Task::Translation);
        let asked = crate::commands::Pages::default();
        let (sources, lines) = printed(async {
            commands::inspect(
                engine,
                std::slice::from_ref(&path),
                task,
                &mut asked.of(engine, task),
                OUT,
            )
        })
        .await;
        assert_eq!(sources.unwrap().len(), 1, "{name}");
        assert_eq!(
            lines[0]["warning"],
            serde_json::json!({
                "source_id": lines[0]["warning"]["source_id"],
                "kind": "only_words",
                "pictures": pictures,
                "comments": comments,
            }),
            "{name}"
        );
    }
}
