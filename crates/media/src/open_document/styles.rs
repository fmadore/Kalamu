//! The styles of paragraphs an OpenDocument file defines: those its writer chose by their names,
//! and those the program made for a paragraph set otherwise than its style says.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::written::xml::attribute;
use crate::written::{Style, Styles};

/// Adds the styles of paragraphs the part defines in the element `among`.
pub(super) fn read(xml: &[u8], among: &str, known: &mut Styles) -> Result<(), String> {
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut inside = false;
    let mut open: Option<(String, Style)> = None;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) => match e.local_name().as_ref() {
                name if name == among => inside = true,
                "style" if inside && attribute(&e, "family").as_deref() == Some("paragraph") => {
                    open = attribute(&e, "name").map(|id| (id.clone(), named(id, &e)));
                }
                "paragraph-properties" => {
                    if let Some((_, style)) = open.as_mut() {
                        style.left = attribute(&e, "margin-left")
                            .or_else(|| attribute(&e, "margin"))
                            .and_then(|length| twips(&length));
                    }
                }
                _ => {}
            },
            Event::End(e) => match e.local_name().as_ref() {
                "style" => known.extend(open.take()),
                name if name == among => return Ok(()),
                _ => {}
            },
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

/// A style as its element says it, without its measures: `id` is its name with what no name of
/// the file may hold written out, and what the program shows is said apart where it differs.
fn named(id: String, e: &BytesStart) -> Style {
    let name = attribute(e, "display-name").unwrap_or_else(|| id.replace("_20_", " "));
    Style {
        list: attribute(e, "list-style-name").is_some_and(|list| !list.is_empty())
            || is_for_lists(&name),
        based_on: attribute(e, "parent-style-name"),
        left: None,
        name,
    }
}

/// LibreOffice's own styles for the items of a list (*List 1*, *Numbering 1 Cont.*) set their
/// paragraphs in, whether or not a list stands around them. Word's *List Paragraph*, kept by a
/// file that was one, is not an item by itself.
fn is_for_lists(name: &str) -> bool {
    (name.starts_with("List ") && name != "List Paragraph") || name.starts_with("Numbering ")
}

/// A length as the standard writes one (`1.5cm`), in twentieths of a point; none for a share of
/// another's (`50%`).
fn twips(length: &str) -> Option<i32> {
    let length = length.trim();
    let (number, unit) = length.split_at(length.find(|c: char| c.is_ascii_alphabetic())?);
    let points = match unit {
        "cm" => 72.0 / 2.54,
        "mm" => 7.2 / 2.54,
        "in" => 72.0,
        "pt" => 1.0,
        "pc" => 12.0,
        "px" => 0.75,
        _ => return None,
    };
    let number: f64 = number.parse().ok()?;
    Some((number * points * 20.0).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::twips;

    #[test]
    fn a_length_is_read_in_each_unit() {
        for (length, expected) in [
            ("0.5902in", 850),
            ("1.499cm", 850),
            ("14.99mm", 850),
            ("42.5pt", 850),
            ("3.54pc", 850),
            ("-0.5cm", -283),
            ("0cm", 0),
        ] {
            assert_eq!(twips(length), Some(expected), "{length}");
        }
        for none in ["", "50%", "cm", "2ic", "1.5"] {
            assert_eq!(twips(none), None, "{none:?}");
        }
    }
}
