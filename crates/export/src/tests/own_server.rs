//! What a file says read it, when that was a server of the researcher's own.

use kalamu_core::{ProvenanceReadOn, ServerRecord};

use super::cited::cited_interview;
use super::labels::docx_document_xml;
use super::tei::placed;
use super::*;

/// Named as the researcher named it in every file a person or a library reads: its id means
/// nothing outside their Kalamu. Removed since, it keeps the name it had when it read the pages.
#[test]
fn a_server_of_ones_own_is_named_by_its_name() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let own = |mut doc: ExportDocument, removed: bool| {
        doc.provenance.provider = ProviderId::new("own-0000abcd");
        doc.setup.provider = doc.provenance.provider.clone();
        doc.provenance.model = "soma-1x-lite".into();
        doc.setup.model = doc.provenance.model.clone();
        let server = Some(ServerRecord {
            name: "Lab & co".into(),
            address: "http://10.0.0.4:8000/v1".into(),
        });
        if removed {
            doc.provenance.read_on = vec![ProvenanceReadOn {
                pieces: vec![1],
                server,
                model: None,
            }];
        } else {
            doc.provenance.server = server;
        }
        doc
    };
    for removed in [false, true] {
        let page = own(placed(&dir), removed);
        let memo = own(cited_interview(), removed);
        for (format, doc) in [
            (ExportFormat::Alto, &page),
            (ExportFormat::PageXml, &page),
            (ExportFormat::Tei, &page),
            (ExportFormat::Markdown, &page),
            (ExportFormat::Docx, &page),
            (ExportFormat::Markdown, &memo),
        ] {
            let written = exporter(format)
                .map(|e| e.export_files(doc))
                .and_then(Result::ok)
                .and_then(|files| files.into_iter().next())
                .map(|file| file.bytes)
                .unwrap_or_default();
            let text = if format == ExportFormat::Docx {
                docx_document_xml(&written)
            } else {
                String::from_utf8_lossy(&written).into_owned()
            };
            assert!(
                text.contains("Lab &amp; co") || text.contains("Lab & co"),
                "{format:?}: {text}"
            );
            assert!(!text.contains("own-0000abcd"), "{format:?}: {text}");
        }
    }
}
