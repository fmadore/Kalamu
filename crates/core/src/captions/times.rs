//! A cue's line of times: `00:01:02,500 --> 00:01:04,000` as SRT writes it, WebVTT's full stop
//! and hours left out, and what other programs make of either. Read loosely where the two times
//! are plain, never where they are not.

/// A cue's two times, and what its line holds after them.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Times<'a> {
    pub start_ms: u64,
    pub end_ms: u64,
    /// A time has one or two digits after its comma.
    pub short: bool,
    /// The line says where the cue stands on the screen.
    pub placed: bool,
    /// Words on the same line.
    pub rest: &'a str,
}

/// The arrow both formats write between a cue's times.
const ARROW: &str = "-->";

/// What a line may say after its times: WebVTT's settings, and SRT's corners of a rectangle.
const PLACES: [&str; 10] = [
    "vertical", "line", "position", "size", "align", "region", "x1", "x2", "y1", "y2",
];

/// The times a line holds. `None` when it is a line of words; an error when it is meant as a
/// line of times and cannot be read.
pub(super) fn read(line: &str) -> Option<Result<Times<'_>, ()>> {
    let arrow = line.split_once(ARROW);
    let Some((start, rest)) = time(line.trim_start()) else {
        let (before, after) = arrow?;
        return (meant(before) || meant(after)).then_some(Err(()));
    };
    // The arrow, or what a program or a translator made of it: `->`, `-- >`, `→`.
    let after = rest.trim_start_matches([' ', '\t', '-', '–', '—', '>', '→']);
    let between = &rest[..rest.len() - after.len()];
    let Some((end, rest)) = time(after).filter(|(_, rest)| ended(rest)) else {
        return arrow.map(|_| Err(()));
    };
    if !between.contains(ARROW) {
        // Without the arrow itself, only times told to the fraction of a second are a cue's:
        // "10:30 → 11:45" is what someone says.
        if start.digits == 0 || end.digits == 0 {
            return None;
        }
        if !between.contains(['>', '→']) {
            return rest.trim().is_empty().then_some(Err(()));
        }
    }
    let (placed, rest) = places(rest);
    Some(Ok(Times {
        start_ms: start.ms,
        end_ms: end.ms,
        short: [start.digits, end.digits]
            .iter()
            .any(|d| (1..3).contains(d)),
        placed,
        rest,
    }))
}

/// A time, and how many digits its fraction of a second has.
struct Time {
    ms: u64,
    digits: usize,
}

/// The time a text opens with, and what follows it.
fn time(text: &str) -> Option<(Time, &str)> {
    let mut groups: Vec<u64> = Vec::new();
    let mut rest = text;
    loop {
        let (digits, after) = digits(rest);
        if digits.is_empty() || digits.len() > 6 {
            return None;
        }
        groups.push(digits.parse().ok()?);
        rest = after;
        match rest.strip_prefix(':') {
            // Hours, minutes, seconds and frames: how long a frame lasts, the file does not say.
            Some(_) if groups.len() == 3 => return None,
            Some(after) => rest = after.trim_start(),
            None => break,
        }
    }
    let mut fraction = "";
    if let Some(after) = rest.strip_prefix([',', '.']) {
        (fraction, rest) = digits(after.trim_start());
        if fraction.is_empty() {
            return None;
        }
    }
    let (hours, minutes, seconds) = match groups.as_slice() {
        [h, m, s] if *m < 60 => (*h, *m, *s),
        [m, s] => (0, *m, *s),
        _ => return None,
    };
    let thousandths: String = fraction.chars().chain("000".chars()).take(3).collect();
    let time = Time {
        ms: ((hours * 60 + minutes) * 60 + seconds) * 1000 + thousandths.parse::<u64>().ok()?,
        digits: fraction.len(),
    };
    (seconds < 60).then_some((time, rest))
}

fn digits(text: &str) -> (&str, &str) {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    text.split_at(end)
}

/// Whether nothing runs on from a time: `00:00:03,000abc` is no time.
fn ended(rest: &str) -> bool {
    rest.is_empty() || rest.starts_with(char::is_whitespace)
}

/// Whether one side of an arrow is meant as a time: it opens on a digit and has a colon in its
/// first word.
fn meant(side: &str) -> bool {
    let first = side.split_whitespace().next().unwrap_or_default();
    first
        .trim_start_matches(['-', '−'])
        .starts_with(|c: char| c.is_ascii_digit())
        && first.contains(':')
}

/// Whether a line's end opens with where the cue stands, and the words left after that.
fn places(rest: &str) -> (bool, &str) {
    let mut left = rest.trim();
    let mut placed = false;
    loop {
        let (word, after) = left.split_once(char::is_whitespace).unwrap_or((left, ""));
        let key = word.split_once(':').map(|(key, _)| key);
        if !key.is_some_and(|k| PLACES.iter().any(|p| k.eq_ignore_ascii_case(p))) {
            return (placed, left);
        }
        placed = true;
        left = after.trim_start();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(line: &str) -> Option<Result<(u64, u64), ()>> {
        read(line).map(|r| r.map(|t| (t.start_ms, t.end_ms)))
    }

    #[test]
    fn the_times_of_both_formats_are_read() {
        for line in [
            "00:01:02,500 --> 00:01:04,000",
            "00:01:02.500 --> 00:01:04.000",
            "01:02.500 --> 01:04.000",
            "0:01:02.500-->0:01:04",
            "  00:01:02,500 --> 00:01:04,000  ",
            // As translation programs leave them.
            "00: 01: 02, 500 -> 00: 01: 04,000",
            "00:01:02,500 -- > 00:01:04,000",
            "00:01:02,500 → 00:01:04,000",
            "00:01:02.500000 --> 00:01:04.000000",
        ] {
            assert_eq!(times(line), Some(Ok((62_500, 64_000))), "{line}");
        }
        // Past a day, and minutes past an hour.
        assert_eq!(
            times("25:00:00.000 --> 25:00:01.000"),
            Some(Ok((90_000_000, 90_001_000)))
        );
        assert_eq!(
            times("90:12.000 --> 90:13.000"),
            Some(Ok((5_412_000, 5_413_000)))
        );
    }

    #[test]
    fn a_short_fraction_is_tenths_or_hundredths_and_is_said_to_be_short() {
        let of = |line| {
            read(line)
                .and_then(Result::ok)
                .map(|t| (t.start_ms, t.end_ms, t.short))
        };
        assert_eq!(
            of("00:00:01,5 --> 00:00:02,250"),
            Some((1_500, 2_250, true))
        );
        assert_eq!(
            of("00:00:01,500 --> 00:00:02,25"),
            Some((1_500, 2_250, true))
        );
        assert_eq!(of("00:00:01 --> 00:00:02,250"), Some((1_000, 2_250, false)));
    }

    #[test]
    fn times_that_cannot_be_read_are_told_from_words() {
        for line in [
            "00:00:0x,000 --> 00:00:03,000",
            "00:00:01,000 --> 00:00:0x,000",
            "00:00:01,000 -->",
            "--> 00:00:03,000",
            "-00:00:01,000 --> 00:00:03,000",
            "00:61:01,000 --> 00:62:03,000",
            "00:00:61,000 --> 00:01:03,000",
            // Frames, whose length the file does not say.
            "00:00:01:12 --> 00:00:03:05",
            "00:00:01,000 --> 00:00:03,000abc",
            // No arrow.
            "00:00:01,000 00:00:03,000",
        ] {
            assert_eq!(times(line), Some(Err(())), "{line}");
        }
        for line in [
            "",
            "Bonjour",
            "1998",
            "10:30, on arrive au port",
            "10:30 -> 11:45",
            "10:30 11:45",
            "de Gao --> à Tombouctou",
            "00:00:01,000 00:00:03,000, dit la machine",
        ] {
            assert_eq!(times(line), None, "{line}");
        }
    }

    #[test]
    fn what_follows_the_times_is_a_place_or_words() {
        let after = |rest: &str| {
            let line = format!("00:01.000 --> 00:02.000 {rest}");
            read(&line)
                .and_then(Result::ok)
                .map(|t| (t.placed, t.rest.to_string()))
        };
        let is = |rest, placed, words: &str| {
            assert_eq!(after(rest), Some((placed, words.to_string())), "{rest}");
        };
        is("align:start position:0%", true, "");
        is("X1:40 X2:600 Y1:20 Y2:50", true, "");
        is("line:0 Bonjour à tous", true, "Bonjour à tous");
        is("Fatou: Bonjour", false, "Fatou: Bonjour");
        is("", false, "");
    }
}
