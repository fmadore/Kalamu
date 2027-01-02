//! Tolerant HTML/XHTML tree parser and charset decoder, all in memory (#590).

use super::entities;

/// Maximum open-element depth kept on the stack, so hostile or deeply nested markup never
/// overflows the stack.
const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone)]
pub(crate) enum Node {
    Element(Element),
    Text(String),
}

#[derive(Debug, Clone)]
pub(crate) struct Element {
    /// Lowercase tag name without XML namespace prefix.
    pub(crate) tag: String,
    /// Lowercase attribute name -> decoded attribute value.
    pub(crate) attrs: Vec<(String, String)>,
    pub(crate) children: Vec<Node>,
}

impl Element {
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name || k.rsplit_once(':').is_some_and(|(_, local)| local == name))
            .map(|(_, v)| v.as_str())
    }

    pub(crate) fn has_attr(&self, name: &str) -> bool {
        self.attr(name).is_some()
    }
}

/// Decodes HTML/XHTML bytes to a `String`, checking BOM, `<meta charset>`, `<meta http-equiv>`,
/// and XML `encoding="..."`, falling back to [`kalamu_core::text_reading::read`].
pub(crate) fn decode_bytes(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return kalamu_core::text_reading::read_as(bytes, kalamu_core::TextReading::Utf16);
    }
    if let Some(label) = sniff_charset(&bytes[..bytes.len().min(4096)])
        && let Some(enc) = encoding_rs::Encoding::for_label(label.as_bytes())
    {
        let (decoded, _, _) = enc.decode(bytes);
        return decoded.into_owned();
    }
    kalamu_core::text_reading::read(bytes)
}

/// Looks for `charset=...` or `encoding="..."` in the leading ASCII head of an HTML/XHTML file.
fn sniff_charset(head: &[u8]) -> Option<String> {
    let ascii: String = head
        .iter()
        .map(|&b| if b.is_ascii() { b as char } else { ' ' })
        .collect();
    let lower = ascii.to_ascii_lowercase();
    for needle in ["charset=", "encoding="] {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(needle) {
            let start = from + pos + needle.len();
            let rest = ascii[start..].trim_start();
            let (value, _) = if let Some(quoted) = rest.strip_prefix('"') {
                quoted.split_once('"').unwrap_or((quoted, ""))
            } else if let Some(quoted) = rest.strip_prefix('\'') {
                quoted.split_once('\'').unwrap_or((quoted, ""))
            } else {
                let end = rest
                    .find(|c: char| {
                        c.is_ascii_whitespace() || matches!(c, ';' | '"' | '\'' | '>' | '/')
                    })
                    .unwrap_or(rest.len());
                (&rest[..end], "")
            };
            let cleaned = value.trim();
            if !cleaned.is_empty() && cleaned.len() <= 40 {
                return Some(cleaned.to_string());
            }
            from = start;
        }
    }
    None
}

/// Parses HTML or XHTML into a list of top-level nodes.
pub(crate) fn parse(html: &str) -> Vec<Node> {
    let mut stack: Vec<Element> = vec![Element {
        tag: String::new(),
        attrs: Vec::new(),
        children: Vec::new(),
    }];
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let Some(rel) = html[i..].find('<') else {
            push_text(&mut stack, &html[i..]);
            break;
        };
        if rel > 0 {
            push_text(&mut stack, &html[i..i + rel]);
        }
        i += rel;
        let tail = &html[i..];
        if tail.starts_with("<!--") {
            i += tail.find("-->").map_or(tail.len(), |end| end + 3);
            continue;
        }
        if tail.starts_with("<![CDATA[") {
            let inner_end = tail.find("]]>").unwrap_or(tail.len());
            push_raw(&mut stack, &tail[9..inner_end]);
            i += (inner_end + 3).min(tail.len());
            continue;
        }
        if tail.starts_with("<!") || tail.starts_with("<?") {
            i += tail.find('>').map_or(tail.len(), |end| end + 1);
            continue;
        }
        if let Some(after_slash) = tail.strip_prefix("</") {
            let Some(end) = after_slash.find('>') else {
                break;
            };
            let raw_name = after_slash[..end].split_whitespace().next().unwrap_or("");
            let name = local_tag(raw_name);
            close_to(&mut stack, &name);
            i += 2 + end + 1;
            continue;
        }
        // Start tag: must begin with ASCII letter after '<', otherwise literal '<'.
        if !tail.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) {
            push_raw(&mut stack, "<");
            i += 1;
            continue;
        }
        let Some((tag, attrs, self_closing, consumed)) = parse_start_tag(tail) else {
            push_raw(&mut stack, "<");
            i += 1;
            continue;
        };
        i += consumed;
        if is_raw_text_tag(&tag) && !self_closing {
            let close_needle = format!("</{tag}");
            let mut end_pos = html.len();
            let mut search = i;
            while search < html.len() {
                let Some(lt) = html[search..].find('<') else {
                    break;
                };
                let at = search + lt;
                if html[at..].len() >= close_needle.len()
                    && html[at..at + close_needle.len()].eq_ignore_ascii_case(&close_needle)
                    && let Some(gt) = html[at + close_needle.len()..].find('>')
                {
                    end_pos = at;
                    let raw = &html[i..end_pos];
                    if tag == "title" {
                        let mut el = Element {
                            tag,
                            attrs,
                            children: Vec::new(),
                        };
                        let text = entities::decode(raw);
                        if !text.is_empty() {
                            el.children.push(Node::Text(text));
                        }
                        if let Some(parent) = stack.last_mut() {
                            parent.children.push(Node::Element(el));
                        }
                    }
                    i = at + close_needle.len() + gt + 1;
                    break;
                }
                search = at + 1;
            }
            if end_pos == html.len() {
                i = html.len();
            }
            continue;
        }
        auto_close_for(&mut stack, &tag);
        let el = Element {
            tag: tag.clone(),
            attrs,
            children: Vec::new(),
        };
        if self_closing || is_void_tag(&tag) || stack.len() >= MAX_DEPTH {
            if let Some(parent) = stack.last_mut() {
                parent.children.push(Node::Element(el));
            }
        } else {
            stack.push(el);
        }
    }
    while stack.len() > 1 {
        if let Some(done) = stack.pop()
            && let Some(parent) = stack.last_mut()
        {
            parent.children.push(Node::Element(done));
        }
    }
    stack.pop().map_or_else(Vec::new, |root| root.children)
}

fn push_text(stack: &mut [Element], raw: &str) {
    let decoded = entities::decode(raw);
    push_raw(stack, &decoded);
}

fn push_raw(stack: &mut [Element], text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(parent) = stack.last_mut() {
        if let Some(Node::Text(prev)) = parent.children.last_mut() {
            prev.push_str(text);
        } else {
            parent.children.push(Node::Text(text.to_string()));
        }
    }
}

fn close_to(stack: &mut Vec<Element>, tag: &str) {
    if tag.is_empty() {
        return;
    }
    // Search up to 24 levels so a stray closing tag never collapses the whole document.
    let min_idx = stack.len().saturating_sub(24).max(1);
    let Some(pos) = (min_idx..stack.len())
        .rev()
        .find(|&idx| stack[idx].tag == tag)
    else {
        return;
    };
    while stack.len() > pos {
        if let Some(done) = stack.pop()
            && let Some(parent) = stack.last_mut()
        {
            parent.children.push(Node::Element(done));
        }
    }
}

fn auto_close_for(stack: &mut Vec<Element>, opening: &str) {
    if matches!(
        opening,
        "p" | "div"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ul"
            | "ol"
            | "dl"
            | "table"
            | "blockquote"
            | "section"
            | "article"
            | "aside"
            | "nav"
            | "header"
            | "footer"
            | "main"
            | "hr"
            | "pre"
            | "figure"
    ) && stack.last().is_some_and(|e| e.tag == "p")
    {
        close_to(stack, "p");
    }
    match opening {
        "li" => {
            if stack.last().is_some_and(|e| e.tag == "li") {
                close_to(stack, "li");
            }
        }
        "dt" | "dd" => {
            if stack.last().is_some_and(|e| e.tag == "dt" || e.tag == "dd") {
                let top = stack.last().map(|e| e.tag.clone()).unwrap_or_default();
                close_to(stack, &top);
            }
        }
        "td" | "th" => {
            if stack.last().is_some_and(|e| e.tag == "td" || e.tag == "th") {
                let top = stack.last().map(|e| e.tag.clone()).unwrap_or_default();
                close_to(stack, &top);
            }
        }
        "tr" => {
            if stack.last().is_some_and(|e| e.tag == "td" || e.tag == "th") {
                let top = stack.last().map(|e| e.tag.clone()).unwrap_or_default();
                close_to(stack, &top);
            }
            if stack.last().is_some_and(|e| e.tag == "tr") {
                close_to(stack, "tr");
            }
        }
        _ => {}
    }
}

fn local_tag(raw: &str) -> String {
    let local = raw.rsplit_once(':').map_or(raw, |(_, local)| local);
    local.to_ascii_lowercase()
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_raw_text_tag(tag: &str) -> bool {
    matches!(
        tag,
        "script" | "style" | "textarea" | "title" | "noscript" | "template"
    )
}

type ParsedStartTag = (String, Vec<(String, String)>, bool, usize);

/// Parses `<tag attr="val" ...>` starting at `tail[0] == '<'`.
fn parse_start_tag(tail: &str) -> Option<ParsedStartTag> {
    let bytes = tail.as_bytes();
    let mut i = 1;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/'
    {
        i += 1;
    }
    let tag = local_tag(&tail[1..i]);
    if tag.is_empty() {
        return None;
    }
    let mut attrs = Vec::new();
    let mut self_closing = false;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        if bytes[i] == b'>' {
            return Some((tag, attrs, self_closing, i + 1));
        }
        if bytes[i] == b'/' {
            self_closing = true;
            i += 1;
            continue;
        }
        self_closing = false;
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let attr_name = tail[name_start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let attr_val = if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                let val = entities::decode(&tail[val_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
                val
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                entities::decode(&tail[val_start..i])
            }
        } else {
            String::new()
        };
        if !attr_name.is_empty() {
            attrs.push((attr_name, attr_val));
        }
    }
    None
}
