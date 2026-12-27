//! A REFI-QDA project exchange file (`.qdpx`, #285), for NVivo, MAXQDA and ATLAS.ti: a zip
//! holding `project.qde`, the project as XML in the standard's namespace
//! (`urn:QDA-XML:project:1.0`, schema `Project.xsd` 1.0), and each document's text as
//! `sources/<GUID>.txt` in UTF-8, as the standard asks of plain text (REFI-QDA 1.5, 8 and 9.1.2).
//!
//! The codes form a tree built from the passages' paths, in the order they first appear; each
//! passage is a `PlainTextSelection` of its document, counted in code points, coded with its
//! code and described with who proposed it. A text's `\r\n` line breaks are written `\n`, and
//! each passage is moved with them ([`Written`]). A passage whose words its text does not hold
//! there is left out rather than written wrong. Identifiers are made from what they name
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
        let written = Written::of(&document.text);
        let (xml, name, source_guid) = source(document, &written, index, &made, &mut codes);
        sources.push_str(&xml);
        texts.push((name, written.text));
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

/// A document's text as `sources/` holds it, its `\r\n` line breaks as `\n`, and where each of
/// its code points has gone.
struct Written {
    text: String,
    /// The code points left out, by their place in the text as it was read, in order.
    left_out: Vec<usize>,
}

impl Written {
    fn of(text: &str) -> Self {
        let mut written = Self {
            text: String::with_capacity(text.len()),
            left_out: Vec::new(),
        };
        let mut chars = text.chars().enumerate().peekable();
        while let Some((at, c)) = chars.next() {
            if c == '\r' && chars.peek().is_some_and(|(_, next)| *next == '\n') {
                written.left_out.push(at);
            } else {
                written.text.push(c);
            }
        }
        written
    }

    /// Where a place in the text as it was read is in the text written.
    fn at(&self, place: usize) -> usize {
        place - self.left_out.partition_point(|&gone| gone < place)
    }
}

/// A document as a `TextSource` with its selections, the name of its text file, and its GUID.
fn source(
    document: &QdaDocument,
    written: &Written,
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
    let chars: Vec<char> = document.text.chars().collect();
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
    let mut seen_passages: std::collections::HashSet<(usize, usize, Vec<String>)> =
        std::collections::HashSet::new();
    let mut seen_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
    for passage in document
        .passages
        .iter()
        .filter(|p| !p.code.is_empty() && p.covers(&chars))
    {
        let (start, end) = (written.at(passage.start), written.at(passage.end));
        if !seen_passages.insert((start, end, passage.code.clone())) {
            continue;
        }
        let code = codes.at(&passage.code, passage.code_about.as_ref());
        let base_key = format!("{id}/{start}/{end}/{}", passage.code.join("/"));
        let mut key = base_key.clone();
        let mut n = 2usize;
        while !seen_keys.insert(key.clone()) {
            key = format!("{base_key}#{n}");
            n += 1;
        }
        out.push_str(&format!(
            "      <PlainTextSelection guid=\"{}\" name=\"{}\" startPosition=\"{}\" endPosition=\"{}\" creationDateTime=\"{made}\">\n",
            guid(&format!("selection/{key}")),
            esc_attr(&excerpt(&passage.quote)),
            start,
            end,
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
