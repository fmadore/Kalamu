//! The figures of every script (a page numbered in Arabic, a year written in N'Ko or Devanagari) and
//! Roman ones.

/// Where the ten figures of each script start, zero first.
const ZEROS: [char; 26] = [
    '0',
    '\u{660}',
    '\u{6F0}',
    '\u{7C0}',
    '\u{966}',
    '\u{9E6}',
    '\u{A66}',
    '\u{AE6}',
    '\u{B66}',
    '\u{BE6}',
    '\u{C66}',
    '\u{CE6}',
    '\u{D66}',
    '\u{DE6}',
    '\u{E50}',
    '\u{ED0}',
    '\u{F20}',
    '\u{1040}',
    '\u{1090}',
    '\u{17E0}',
    '\u{1810}',
    '\u{1B50}',
    '\u{A620}',
    '\u{FF10}',
    '\u{104A0}',
    '\u{1E950}',
];

/// What a figure is worth, in whichever script it is written; `None` for any other character.
pub fn figure(c: char) -> Option<u32> {
    // Asked of every character of a text, and most are plain letters.
    if c.is_ascii() {
        return c.to_digit(10);
    }
    let zero = ZEROS.iter().rev().find(|zero| **zero <= c)?;
    let worth = c as u32 - *zero as u32;
    (worth < 10).then_some(worth)
}

/// What a word written as Roman figures are (`xiv`, `XIX`, not `iiii`) is worth.
pub fn roman(word: &str) -> Option<u32> {
    let worth = |c: char| match c.to_ascii_lowercase() {
        'i' => Some(1),
        'v' => Some(5),
        'x' => Some(10),
        'l' => Some(50),
        'c' => Some(100),
        'd' => Some(500),
        'm' => Some(1000),
        _ => None,
    };
    let mut total: u32 = 0;
    let mut last = 0;
    for value in word.chars().rev().map(worth) {
        let value = value?;
        total = match value < last {
            true => total.checked_sub(value)?,
            false => total.checked_add(value)?,
        };
        last = last.max(value);
    }
    let written = (1..4000).contains(&total).then(|| in_roman(total))?;
    written.eq_ignore_ascii_case(word).then_some(total)
}

/// A number in Roman figures, in small letters.
pub fn in_roman(mut value: u32) -> String {
    const TABLE: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut out = String::new();
    for (n, letters) in TABLE {
        while value >= n {
            out.push_str(letters);
            value -= n;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_is_read_in_its_script() {
        let year = |text: &str| -> Option<String> {
            text.chars()
                .map(|c| figure(c).and_then(|n| char::from_digit(n, 10)))
                .collect()
        };
        for text in [
            "1957",
            "١٩٥٧",
            "۱۹۵۷",
            "߁߉߅߇",
            "१९५७",
            "๑๙๕๗",
            "１９５７",
            "𞥑𞥙𞥕𞥗",
        ] {
            assert_eq!(year(text).as_deref(), Some("1957"), "{text}");
        }
        for c in ['a', 'é', 'م', '²', '½', 'Ⅷ', '٪', '٫', '\u{66A}', '：'] {
            assert_eq!(figure(c), None, "{c}");
        }
        assert!(ZEROS.is_sorted());
    }

    #[test]
    fn a_word_is_a_roman_figure_only_as_one_is_written() {
        for n in 1..4000 {
            assert_eq!(roman(&in_roman(n)), Some(n), "{n}");
        }
        assert_eq!(roman("XIX"), Some(19));
        assert_eq!(roman("MCMLVII"), Some(1957));
        for word in ["", "iiii", "vx", "ic", "civil", "de", "xixe", "mmmm"] {
            assert_eq!(roman(word), None, "{word}");
        }
    }
}
