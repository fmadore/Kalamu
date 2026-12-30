//! A library's volume from its IIIF manifest address, against a stand-in library on this
//! computer (the crate's own tests' client, `Library::for_tests`; the command line's own client
//! refuses this computer and the local network before anything is sent): the manifest read and
//! said, its pages fetched into the data folder, made one document and read; fetched again from
//! what was kept, not asked again; and refused, with nothing sent, once the volume is a document
//! of a project kept on this computer.

use kalamu_iiif::Library;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::job_commands::Desk;
use super::*;
use crate::Command;

/// The command line's words, as a script types them, run on `shell` with `library`.
async fn cli(shell: &Shell, library: &Library, words: &[&str]) -> Result<Code, CliError> {
    let parsed = command_line(words).unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
    match parsed.command {
        Command::Run(args) => commands::run_with(shell, (*args).asked()?, library, OUT).await,
        Command::Library(args) => crate::library::read(shell, library, args, OUT).await,
        _ => panic!("not a command these tests run"),
    }
}

/// A folio's picture, each one its own: two pages alike would be one piece to the cache, and
/// the second read from the first's answer whenever it started after it.
fn png(folio: u8) -> Vec<u8> {
    let mut picture = image::RgbImage::new(1200, 1600);
    picture.put_pixel(0, 0, image::Rgb([folio, 0, 0]));
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(picture)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}

/// A register of two folios, as a library serves its manifest and images; each image asked
/// `asked` times at most.
async fn library_of_two(asked: u64) -> MockServer {
    let server = MockServer::start().await;
    let base = server.uri();
    let canvas = |n: u32, label: &str| {
        serde_json::json!({
            "id": format!("{base}/canvas/{n}"),
            "type": "Canvas",
            "label": {"en": [label]},
            "width": 1200,
            "height": 1600,
            "items": [{
                "id": format!("{base}/canvas/{n}/page"),
                "type": "AnnotationPage",
                "items": [{
                    "id": format!("{base}/canvas/{n}/image"),
                    "type": "Annotation",
                    "motivation": "painting",
                    "target": format!("{base}/canvas/{n}"),
                    "body": {
                        "id": format!("{base}/img/{n}.png"),
                        "type": "Image",
                        "format": "image/png",
                        "width": 1200,
                        "height": 1600
                    }
                }]
            }]
        })
    };
    let manifest = serde_json::json!({
        "@context": "http://iiif.io/api/presentation/3/context.json",
        "id": format!("{base}/manifest.json"),
        "type": "Manifest",
        "label": {"en": ["Register of Kankan, 1904"]},
        "metadata": [{"label": {"en": ["Shelfmark"]}, "value": {"none": ["MS. Kankan 1"]}}],
        "requiredStatement": {
            "label": {"en": ["Terms of Use"]},
            "value": {"en": ["Photo: Example Library, CC BY 4.0"]}
        },
        "rights": "http://creativecommons.org/licenses/by/4.0/",
        "items": [canvas(1, "f. 1r"), canvas(2, "f. 1v")]
    });
    Mock::given(method("GET"))
        .and(path("/manifest.json"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(manifest.to_string().into_bytes(), "application/ld+json"),
        )
        .mount(&server)
        .await;
    for n in 1..=2 {
        Mock::given(method("GET"))
            .and(path(format!("/img/{n}.png")))
            .respond_with(ResponseTemplate::new(200).set_body_raw(png(n), "image/png"))
            .expect(0..=asked)
            .mount(&server)
            .await;
    }
    server
}

#[tokio::test(flavor = "multi_thread")]
async fn a_volume_is_read_fetched_once_into_the_data_folder_and_read_as_one_document() {
    let d = Desk::new();
    let shell = d.shell();
    // Each image asked once: the second run reads the pages kept.
    let server = library_of_two(1).await;
    let library = Library::for_tests();
    let address = format!("{}/manifest.json", server.uri());
    let results = d.f.results().display().to_string();

    // Read and said, nothing fetched.
    assert_eq!(
        cli(&shell, &library, &["library", &address]).await.unwrap(),
        Code::Done
    );
    assert!(!d.f.data().join("libraries").exists());

    // *Letters* writes beside its files: a library's pages lie in the data folder.
    let beside = cli(
        &shell,
        &library,
        &["run", "-p", "letters", "--library", &address],
    )
    .await;
    assert!(matches!(beside, Err(CliError::Usage(_))), "{beside:?}");
    assert!(!d.f.data().join("libraries").exists());

    let run = [
        "run",
        "-p",
        "letters",
        "--library",
        &address,
        "--out",
        &results,
    ];
    assert_eq!(cli(&shell, &library, &run).await.unwrap(), Code::Done);
    let job = d.job(&shell);
    assert_eq!(job.sources.len(), 1, "one document of the volume's pages");
    let document = &job.sources[0];
    assert_eq!(document.file_name, "Register of Kankan, 1904");
    let pages = &document.pages;
    assert_eq!(pages.len(), 2);
    let origin = pages[0].origin.as_ref().unwrap();
    assert_eq!(origin.manifest, address);
    assert_eq!(origin.label.as_deref(), Some("f. 1r"));
    assert!(pages.iter().all(|p| {
        p.path
            .starts_with(&d.f.data().join("libraries").display().to_string())
    }));
    assert_eq!(d.calls(), 2, "each page read");

    // Again, one page only: from what was kept, the library not asked for it again.
    let dry = [
        "run",
        "-p",
        "letters",
        "--library",
        &address,
        "--pages",
        "2",
        "--dry-run",
        "--out",
        &results,
    ];
    assert_eq!(cli(&shell, &library, &dry).await.unwrap(), Code::Done);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);

    // Pages outside the volume, and a volume read beside files, are refused.
    for pages in ["3", "0-1", "2-1", "one"] {
        let words = [
            "run",
            "-p",
            "letters",
            "--library",
            &address,
            "--pages",
            pages,
            "--out",
            &results,
        ];
        let refused = cli(&shell, &library, &words).await;
        assert!(
            matches!(refused, Err(CliError::Usage(_))),
            "{pages}: {refused:?}"
        );
    }
    for files in [&["a.pdf"][..], &["--files-from", "list.txt"]] {
        let words = [&["run", "-p", "l", "--library", "x"][..], files].concat();
        assert!(command_line(words).is_err(), "{files:?}");
    }
    let words = ["run", "-p", "l", "--library", "x", "--bibliography-pages"];
    assert!(
        command_line(words).is_err(),
        "looked for in files, not in a volume"
    );
    // Pages of a file, where there is only the volume.
    let words = [
        "run",
        "-p",
        "letters",
        "--library",
        &address,
        "--pages",
        "a.pdf=1",
        "--out",
        &results,
    ];
    let refused = cli(&shell, &library, &words).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_volume_of_a_project_kept_here_is_refused_and_this_computer_is_never_asked() {
    let d = Desk::new();
    let shell = d.shell();
    let server = library_of_two(1).await;
    let library = Library::for_tests();
    let address = format!("{}/manifest.json", server.uri());
    let results = d.f.results().display().to_string();
    let run = [
        "run",
        "-p",
        "letters",
        "--library",
        &address,
        "--out",
        &results,
    ];
    assert_eq!(cli(&shell, &library, &run).await.unwrap(), Code::Done);
    // The volume read joins a project kept on this computer.
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    projects.link_job(project, d.job(&shell).id, None).unwrap();
    projects.set_kept_here(project, true).unwrap();
    let calls = d.calls();

    let Err(e) = cli(&shell, &library, &run).await else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    assert_eq!(d.calls(), calls);

    // The command line's own client: this computer and the local network refused before
    // anything is sent.
    let own = crate::library::client();
    for address in [
        "https://127.0.0.1/manifest.json",
        "https://localhost/m.json",
        "https://scanner.local/m.json",
    ] {
        let refused = cli(&shell, &own, &["library", address]).await;
        assert!(
            matches!(refused, Err(CliError::Usage(_))),
            "{address}: {refused:?}"
        );
    }
}
