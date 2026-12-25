//! Pages read in blocks on a server of the researcher's own (#84): a stand-in for Ollama on
//! 127.0.0.1 (never a real one) with a model that says where the text of a page sits, as Soma-1X
//! Lite does, added with `servers add`, then given a PDF by `run`, which writes its ALTO, its
//! PAGE XML and its searchable PDF.

use std::sync::Arc;

use kalamu_core::JobStatus;
use kalamu_core::page_blocks::INSTRUCTION;
use wiremock::{Request, Respond, ResponseTemplate};

use super::servers::{READER, add, ollama_answering, run, saved, says};
use super::{Folder, OUT};
use crate::commands::{self, RunAsked};
use crate::exit::Code;
use crate::keys::CliKeys;
use crate::shell::{Shell, Wiring};

/// Reads the trial's picture, fills its form with a sentence, and any page asked for in blocks
/// as Soma-1X Lite read the trial's.
struct Soma;

impl Respond for Soma {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let body = String::from_utf8_lossy(&request.body);
        if body.contains(INSTRUCTION) {
            says(include_str!(
                "../../../providers/src/own/trial-page-soma.txt"
            ))
        } else if body.contains("\"format\"") {
            says(r#"{"city":"Bamako","year":"They were in Bamako in 1957."}"#)
        } else {
            says("KALAMU\n4729")
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_that_says_where_its_text_sits_writes_the_files_that_need_it() {
    let f = Folder::new();
    let mock = ollama_answering(Soma).await;
    let added = run(&mut f.shell(), add(&mock.uri(), false), None, "").await;
    assert_eq!(added.unwrap(), Code::Done);
    let servers = saved(&f);
    let model = &servers.servers[0].models[0];
    assert!(model.reads_pages && model.places_text, "{model:?}");
    assert!(!model.fills_forms, "{model:?}");

    let http = kalamu_providers::client();
    let shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(kalamu_shell::servers::providers(&[], &http, &servers)),
            keys: Arc::new(CliKeys::given(&[])),
        },
    )
    .unwrap();
    std::fs::write(
        f.letter(),
        kalamu_media::sample_pdf(&[(595.0, 842.0)], false),
    )
    .unwrap();
    let mut asked = RunAsked {
        files: vec![f.letter()],
        out: Some(f.results()),
        ..RunAsked::default()
    };
    asked.choices.models = vec![format!("{}/{READER}", servers.servers[0].id)];
    asked.choices.formats = vec!["alto".into(), "page-xml".into(), "searchable-pdf".into()];
    assert_eq!(commands::run(&shell, asked, OUT).await.unwrap(), Code::Done);

    let job = shell.engine.jobs().unwrap().remove(0);
    let job = shell.engine.job(job.id).unwrap();
    assert_eq!(job.status, JobStatus::Completed);
    let mut written: Vec<String> = std::fs::read_dir(f.results())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    written.sort();
    assert_eq!(
        written,
        [
            "letter.alto.xml",
            "letter.p0001.page.xml",
            "letter.provenance.json",
            "letter.searchable.pdf"
        ]
    );
    let alto = std::fs::read_to_string(f.results().join("letter.alto.xml")).unwrap();
    assert!(alto.contains("CONTENT=\"KALAMU\""), "{alto}");
}
