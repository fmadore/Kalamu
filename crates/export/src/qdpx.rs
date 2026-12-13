//! A REFI-QDA project exchange file (`.qdpx`, #285), for NVivo, MAXQDA and ATLAS.ti: a zip
//! holding `project.qde`, the project as XML in the standard's namespace
//! (`urn:QDA-XML:project:1.0`, schema `Project.xsd` 1.0), and each document's text as
//! `sources/<GUID>.txt` in UTF-8, as the standard asks of plain text (REFI-QDA 1.5, 8 and 9.1.2).
//!
//! The codes form a tree built from the passages' paths, in the order they first appear; each
//! passage is a `PlainTextSelection` of its document, counted in code points, coded with its
//! code and described with who proposed it. A passage that does not lie inside its text is left
//! out rather than written wrong. Identifiers are made from what they name
//! ([`kalamu_core::qda::guid`]), so the same project exported twice gives the same file.

use std::io::{Cursor, Write};

use kalamu_core::ExportError;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::qda::{QdaDocument, QdaProject, guid};

use crate::layout::{esc as esc_attr, esc_content};

const FORMAT: &str = "REFI-QDA";

/// The project as a `.qdpx` file's bytes.
pub fn qdpx(project: &QdaProject) -> Result<Vec<u8>, ExportError> {
    let (qde, texts) = qde(project);
    let fail = |e: &dyn std::fmt::Display| ExportError::Write {
        format: FORMAT,
        message: e.to_string(),
    };
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("project.qde", options)
        .map_err(|e| fail(&e))?;
    zip.write_all(qde.as_bytes()).map_err(|e| fail(&e))?;
    for (name, text) in texts {
        zip.start_file(format!("sources/{name}"), options)
            .map_err(|e| fail(&e))?;
        zip.write_all(text.as_bytes()).map_err(|e| fail(&e))?;
    }
    let cursor = zip.finish().map_err(|e| fail(&e))?;
    Ok(cursor.into_inner())
}

/// A code of the tree: its name, path, description and children, in the order first met.
struct Code {
    name: String,
    guid: String,
    about: Option<String>,
    children: Vec<Code>,
}

impl Code {
    /// The code at `path` under this one, made on the way when missing; its GUID.
    fn at(&mut self, path: &[String], about: Option<&String>) -> String {
        let Some((first, rest)) = path.split_first() else {
            return self.guid.clone();
        };
        let at = match self.children.iter().position(|c| &c.name == first) {
            Some(at) => at,
            None => {
                self.children.push(Code {
                    name: first.clone(),
                    guid: guid(&format!("code/{}/{first}", self.guid)),
                    about: None,
                    children: Vec::new(),
                });
                self.children.len() - 1
            }
        };
        let child = &mut self.children[at];
        if rest.is_empty() && child.about.is_none() {
            child.about = about.filter(|a| !a.trim().is_empty()).cloned();
        }
        child.at(rest, about)
    }

    fn write(&self, out: &mut String, depth: usize) {
        let pad = "  ".repeat(depth);
        out.push_str(&format!(
            "{pad}<Code guid=\"{}\" name=\"{}\" isCodable=\"true\"",
            self.guid,
            esc_attr(&self.name)
        ));
        if self.about.is_none() && self.children.is_empty() {
            out.push_str("/>\n");
            return;
        }
        out.push_str(">\n");
        if let Some(about) = &self.about {
            out.push_str(&format!(
                "{pad}  <Description>{}</Description>\n",
                esc_content(about)
            ));
        }
        for child in &self.children {
            child.write(out, depth + 1);
        }
        out.push_str(&format!("{pad}</Code>\n"));
    }
}

/// `project.qde`, and each document's text file by its name in `sources/`.
fn qde(project: &QdaProject) -> (String, Vec<(String, String)>) {
    let made = project.made_at.utc_date_time();
    let mut codes = Code {
        name: String::new(),
        guid: guid("codes"),
        about: None,
        children: Vec::new(),
    };
    let mut sources = String::new();
    let mut texts = Vec::new();
    let mut source_guids = Vec::with_capacity(project.documents.len());
    for (index, document) in project.documents.iter().enumerate() {
        let (xml, name, source_guid) = source(document, index, &made, &mut codes);
        sources.push_str(&xml);
        texts.push((name, document.text.replace("\r\n", "\n")));
        source_guids.push(source_guid);
    }

    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!(
        "<Project xmlns=\"urn:QDA-XML:project:1.0\" name=\"{}\" origin=\"{}\" creationDateTime=\"{made}\">\n",
        esc_attr(&project.name),
        esc_attr(&project.origin),
    ));
    if !codes.children.is_empty() {
        out.push_str("  <CodeBook>\n    <Codes>\n");
        for code in &codes.children {
            code.write(&mut out, 3);
        }
        out.push_str("    </Codes>\n  </CodeBook>\n");
    }
    if !project.variables.is_empty() {
        out.push_str("  <Variables>\n");
        for var in &project.variables {
            let v_guid = guid(&format!("variable/{}", var.key));
            out.push_str(&format!(
                "    <Variable guid=\"{v_guid}\" name=\"{}\" typeOfVariable=\"Text\">\n",
                esc_attr(&var.name),
            ));
            if let Some(about) = &var.about
                && !about.trim().is_empty()
            {
                out.push_str(&format!(
                    "      <Description>{}</Description>\n",
                    esc_content(about),
                ));
            }
            out.push_str("    </Variable>\n");
        }
        out.push_str("  </Variables>\n");
    }
    if !project.cases.is_empty() {
        out.push_str("  <Cases>\n");
        for (idx, case) in project.cases.iter().enumerate() {
            let c_guid = guid(&format!("case/{idx}/{}", case.name));
            out.push_str(&format!(
                "    <Case guid=\"{c_guid}\" name=\"{}\">\n",
                esc_attr(&case.name),
            ));
            if let Some(about) = &case.about
                && !about.trim().is_empty()
            {
                out.push_str(&format!(
                    "      <Description>{}</Description>\n",
                    esc_content(about),
                ));
            }
            for (var_key, value) in &case.values {
                if value.trim().is_empty() {
                    continue;
                }
                let v_guid = guid(&format!("variable/{var_key}"));
                out.push_str(&format!(
                    "      <VariableValue>\n        <VariableRef targetGUID=\"{v_guid}\"/>\n        <TextValue>{}</TextValue>\n      </VariableValue>\n",
                    esc_content(value),
                ));
            }
            for &src_idx in &case.source_indices {
                if let Some(s_guid) = source_guids.get(src_idx) {
                    out.push_str(&format!("      <SourceRef targetGUID=\"{s_guid}\"/>\n"));
                }
            }
            out.push_str("    </Case>\n");
        }
        out.push_str("  </Cases>\n");
    }
    if !project.documents.is_empty() {
        out.push_str("  <Sources>\n");
        out.push_str(&sources);
        out.push_str("  </Sources>\n");
    }
    if !project.notes.is_empty() {
        out.push_str("  <Notes>\n");
        for note in &project.notes {
            let n_guid = guid(&format!("note/{}", note.key));
            let created = note.created_at.utc_date_time();
            out.push_str(&format!(
                "    <Note guid=\"{n_guid}\" name=\"{}\" creationDateTime=\"{created}\">\n      <PlainTextContent>{}</PlainTextContent>\n    </Note>\n",
                esc_attr(&note.name),
                esc_content(&note.body),
            ));
        }
        out.push_str("  </Notes>\n");
    }
    if !project.sets.is_empty() {
        out.push_str("  <Sets>\n");
        for set in &project.sets {
            let set_guid = guid(&format!("set/{}", set.key));
            out.push_str(&format!(
                "    <Set guid=\"{set_guid}\" name=\"{}\">\n",
                esc_attr(&set.name),
            ));
            if let Some(about) = &set.about
                && !about.trim().is_empty()
            {
                out.push_str(&format!(
                    "      <Description>{}</Description>\n",
                    esc_content(about),
                ));
            }
            for &src_idx in &set.source_indices {
                if let Some(s_guid) = source_guids.get(src_idx) {
                    out.push_str(&format!("      <MemberSource targetGUID=\"{s_guid}\"/>\n"));
                }
            }
            out.push_str("    </Set>\n");
        }
        out.push_str("  </Sets>\n");
    }
    out.push_str("</Project>\n");
    (out, texts)
}

/// A document as a `TextSource` with its selections, the name of its text file, and its GUID.
fn source(
    document: &QdaDocument,
    index: usize,
    made: &str,
    codes: &mut Code,
) -> (String, String, String) {
    let id = guid(&format!(
        "source/{index}/{}/{}",
        document.name,
        sha256_hex(document.text.as_bytes())
    ));
    let file = format!("{id}.txt");
    let text = document.text.replace("\r\n", "\n");
    let chars: Vec<char> = text.chars().collect();
    let mut out = format!(
        "    <TextSource guid=\"{id}\" name=\"{}\" plainTextPath=\"internal://{file}\" creationDateTime=\"{made}\">\n",
        esc_attr(&document.name)
    );
    if !document.about.trim().is_empty() {
        out.push_str(&format!(
            "      <Description>{}</Description>\n",
            esc_content(&document.about)
        ));
    }
    for passage in document
        .passages
        .iter()
        .filter(|p| !p.code.is_empty() && p.fits(chars.len()))
    {
        let code = codes.at(&passage.code, passage.code_about.as_ref());
        let key = format!(
            "{id}/{}/{}/{}",
            passage.start,
            passage.end,
            passage.code.join("/")
        );
        let quoted: String = chars[passage.start..passage.end].iter().collect();
        out.push_str(&format!(
            "      <PlainTextSelection guid=\"{}\" name=\"{}\" startPosition=\"{}\" endPosition=\"{}\" creationDateTime=\"{made}\">\n",
            guid(&format!("selection/{key}")),
            esc_attr(&excerpt(&quoted)),
            passage.start,
            passage.end,
        ));
        if !passage.about.trim().is_empty() {
            out.push_str(&format!(
                "        <Description>{}</Description>\n",
                esc_content(&passage.about)
            ));
        }
        out.push_str(&format!(
            "        <Coding guid=\"{}\" creationDateTime=\"{made}\">\n          <CodeRef targetGUID=\"{code}\"/>\n        </Coding>\n",
            guid(&format!("coding/{key}")),
        ));
        out.push_str("      </PlainTextSelection>\n");
    }
    out.push_str("    </TextSource>\n");
    (out, file, id)
}

/// A passage's name: its first words, on one line, cut at about sixty characters.
fn excerpt(quoted: &str) -> String {
    const MOST: usize = 60;
    let line = quoted.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= MOST {
        return line;
    }
    let cut: String = line.chars().take(MOST).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{cut}…")
}
