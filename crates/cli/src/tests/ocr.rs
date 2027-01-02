//! PAGE XML and ALTO XML imported as placed extractions (#699) from `kalamu-cli`: `ocr check`,
//! `ocr import` (single file, ordered multi-file, optional `--scan` / `--scans-beside`, project
//! attachment), and `ocr pair` (pairing, warnings, `--none`).

use serde_json::Value;

use super::*;

const PAGE_1: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2019-07-15">
  <Metadata>
    <Creator>Kraken 5.2</Creator>
  </Metadata>
  <Page imageFilename="letter.pdf#page=1" imageWidth="612" imageHeight="792">
    <TextRegion id="r1">
      <Coords points="40,80 500,80 500,200 40,200"/>
      <TextLine id="l1">
        <Coords points="50,100 480,100 480,140 50,140"/>
        <TextEquiv><Unicode>Bonjour depuis Dakar</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>
"#;

const PAGE_2: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2019-07-15">
  <Page imageFilename="letter.pdf#page=2" imageWidth="612" imageHeight="792">
    <TextRegion id="r1">
      <Coords points="40,80 500,80 500,200 40,200"/>
      <TextLine id="l1">
        <Coords points="50,100 480,100 480,140 50,140"/>
        <TextEquiv><Unicode>Seconde page</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>
"#;

struct Desk {
    folder: Folder,
    shell: Shell,
}

impl Desk {
    fn new() -> Self {
        let folder = Folder::new();
        let shell = folder.shell();
        Self { folder, shell }
    }

    fn put(&self, name: &str, content: impl AsRef<[u8]>) -> String {
        let path = self.folder.dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        path.display().to_string()
    }

    async fn run(&mut self, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
        let cli = command_line(words).unwrap();
        printed(crate::dispatch_with_shell(
            &mut self.shell,
            cli.command,
            false,
            OUT,
        ))
        .await
    }

    async fn done(&mut self, words: &[&str]) -> Vec<Value> {
        let (ended, lines) = self.run(words).await;
        assert_eq!(ended.unwrap(), Code::Done);
        lines
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ocr_check_reports_valid_and_malformed_xml() {
    let mut d = Desk::new();
    let good = d.put("page1.xml", PAGE_1);
    let broken = d.put(
        "broken.xml",
        "<PcGts>\n  <Page imageWidth=\"100\"/>\n</PcGts>",
    );

    let (ended, lines) = d.run(&["ocr", "check", &good, &broken]).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["event"], "ocr_xml");
    assert_eq!(lines[0]["ok"], true);
    assert_eq!(lines[0]["preview"]["first_line"], "Bonjour depuis Dakar");
    assert_eq!(lines[1]["event"], "ocr_xml");
    assert_eq!(lines[1]["ok"], false);
    assert_eq!(lines[1]["refused"]["line"], 2);
    assert_eq!(lines[1]["refused"]["element"], "Page");
}

#[tokio::test(flavor = "multi_thread")]
async fn ocr_import_combines_single_page_xml_and_pairs_or_unpairs_pdf() {
    let mut d = Desk::new();
    let p1 = d.put("p01.page.xml", PAGE_1);
    let p2 = d.put("p02.page.xml", PAGE_2);
    let pdf = d.put(
        "letter.pdf",
        kalamu_media::sample_pdf(&[(612.0, 792.0), (612.0, 792.0)], false),
    );

    // Importing two single-page PAGE XML files combines them into one 2-page document by default.
    let lines = d
        .done(&["ocr", "import", &p1, &p2, "--name", "Lettre"])
        .await;
    assert_eq!(lines[0]["event"], "imported");
    assert_eq!(lines[0]["documents"], 1);
    assert_eq!(lines[1]["event"], "ocr_xml");
    assert_eq!(lines[1]["pages"], 2);
    let job_id = lines[0]["job"].as_str().unwrap().to_string();

    // Pair the PDF afterwards via `kalamu-cli ocr pair`.
    let paired = d.done(&["ocr", "pair", &job_id, &pdf]).await;
    assert_eq!(paired[0]["event"], "paired");
    assert_eq!(paired[0]["scan"]["file_name"], "letter.pdf");

    // Remove the pairing with `--none`.
    let unpaired = d.done(&["ocr", "pair", &job_id, "--none"]).await;
    assert_eq!(unpaired[0]["event"], "paired");
    assert!(unpaired[0]["scan"].is_null());
}
