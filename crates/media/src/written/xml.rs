//! What reading the XML of any word processor's file takes.

use std::borrow::Cow;

use quick_xml::events::{BytesStart, Event};

/// An attribute by its name without the prefix.
pub(crate) fn attribute(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find_map(|a| (a.key.local_name().as_ref() == name).then(|| a.value.into_owned()))
}

/// The words an event holds, its line ends written one way.
pub(crate) fn words<'a>(event: &Event<'a>) -> Option<Cow<'a, str>> {
    match event {
        Event::Text(t) => Some(t.xml10_content()),
        Event::CData(t) => Some(t.xml10_content()),
        Event::GeneralRef(r) => match r.resolve_char_ref() {
            Ok(Some(c)) => Some(c.to_string().into()),
            _ => quick_xml::escape::resolve_predefined_entity(r).map(Cow::from),
        },
        _ => None,
    }
}
