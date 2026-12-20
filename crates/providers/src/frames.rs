//! A streamed answer cut into the records it is made of, whatever the bytes' arrival cut it
//! into: server-sent events, which end at a blank line ([`EVENT`]), for the cloud providers,
//! and JSON lines ([`LINE`]) for Ollama. One record may arrive over several chunks and one chunk
//! hold several records; a carriage return is dropped wherever it stands, JSON escaping any in
//! its strings.

/// Where a server-sent event ends.
pub(crate) const EVENT: &[u8] = b"\n\n";
/// Where a JSON line ends.
pub(crate) const LINE: &[u8] = b"\n";

/// The bytes received and not yet read as a whole record.
#[derive(Debug, Default)]
pub(crate) struct Frames {
    pending: Vec<u8>,
}

impl Frames {
    /// Keeps the bytes received, for [`Frames::next`].
    pub(crate) fn push(&mut self, bytes: &[u8]) {
        self.pending.extend(bytes.iter().filter(|b| **b != b'\r'));
    }

    /// The next whole record ending at `end`, its ending included; `None` until one has
    /// arrived whole. A record is never cut inside a character, `end` being plain ASCII.
    pub(crate) fn next(&mut self, end: &[u8]) -> Option<String> {
        let at = self.pending.windows(end.len()).position(|w| w == end)?;
        let record: Vec<u8> = self.pending.drain(..at + end.len()).collect();
        Some(String::from_utf8_lossy(&record).into_owned())
    }

    /// What is left once the answer has ended, when it is more than blank space: a last record
    /// without its ending.
    pub(crate) fn rest(&mut self) -> Option<String> {
        if self.pending.iter().all(u8::is_ascii_whitespace) {
            self.pending.clear();
            return None;
        }
        let rest = std::mem::take(&mut self.pending);
        Some(String::from_utf8_lossy(&rest).into_owned())
    }

    /// What a server-sent event carries: its `data:` lines, the one space after the colon
    /// dropped, joined by a new line as the standard says. `None` for an event with no data (a
    /// comment, a lone `event:` line), which every reader skips.
    pub(crate) fn data(event: &str) -> Option<String> {
        let data: Vec<&str> = event
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(|d| d.strip_prefix(' ').unwrap_or(d))
            .collect();
        (!data.is_empty()).then(|| data.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_are_read_whole_however_the_bytes_arrive() {
        let mut frames = Frames::default();
        frames.push(b"{\"a\":1}\r\n{\"b\":");
        assert_eq!(frames.next(LINE).as_deref(), Some("{\"a\":1}\n"));
        assert_eq!(frames.next(LINE), None, "the second line is not whole yet");
        frames.push("\"é\"}\n{\"c\":3}".as_bytes());
        assert_eq!(frames.next(LINE).as_deref(), Some("{\"b\":\"é\"}\n"));
        assert_eq!(frames.next(LINE), None);
        assert_eq!(frames.rest().as_deref(), Some("{\"c\":3}"));
        assert_eq!(frames.rest(), None);

        let mut events = Frames::default();
        events.push(b"data: 1\n\ndata: 2\n");
        assert_eq!(events.next(EVENT).as_deref(), Some("data: 1\n\n"));
        assert_eq!(events.next(EVENT), None);
        events.push(b"\n \n");
        assert_eq!(events.next(EVENT).as_deref(), Some("data: 2\n\n"));
        assert_eq!(events.rest(), None, "blank space is not a record");
    }

    #[test]
    fn a_character_cut_between_two_chunks_is_read_whole() {
        let mut frames = Frames::default();
        let bytes = "«é»\n".as_bytes();
        frames.push(&bytes[..2]);
        assert_eq!(frames.next(LINE), None);
        frames.push(&bytes[2..]);
        assert_eq!(frames.next(LINE).as_deref(), Some("«é»\n"));
    }

    #[test]
    fn an_events_data_lines_are_joined_and_an_event_without_any_is_skipped() {
        assert_eq!(
            Frames::data("event: x\ndata: {\"a\":\ndata:1}\n\n").as_deref(),
            Some("{\"a\":\n1}")
        );
        assert_eq!(
            Frames::data("data:  two spaces\n\n").as_deref(),
            Some(" two spaces")
        );
        assert_eq!(Frames::data(": keep-alive\n\n"), None);
        assert_eq!(Frames::data("event: ping\n\n"), None);
    }
}
