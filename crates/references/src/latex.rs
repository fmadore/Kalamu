//! A BibTeX value as plain text. Zotero writes UTF-8 by default, with only `&`, `%`, `$`, `#`
//! and `_` escaped and braces protecting capitals; a file from another tool, or Zotero set to
//! another character set, writes accents as LaTeX (`{\'e}`, `\"{o}`, `\c{c}`). Both are read
//! back into their characters. A command Kalamu does not know (`\emph`) is dropped and its text
//! kept.

use unicode_normalization::UnicodeNormalization;

/// `raw` without its LaTeX: escapes and accents as characters, braces out, `~` a space, `--` and
/// `---` as dashes, runs of spaces made one.
pub(crate) fn plain(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => i = command(&chars, i + 1, &mut out),
            '{' | '}' => i += 1,
            '~' => {
                out.push(' ');
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    let dashed = out.replace("---", "\u{2014}").replace("--", "\u{2013}");
    dashed
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .nfc()
        .collect()
}

/// The combining mark an accent command puts on its letter.
fn accent(c: char) -> Option<char> {
    Some(match c {
        '\'' => '\u{0301}',
        '`' => '\u{0300}',
        '^' => '\u{0302}',
        '"' => '\u{0308}',
        '~' => '\u{0303}',
        '=' => '\u{0304}',
        '.' => '\u{0307}',
        'u' => '\u{0306}',
        'v' => '\u{030C}',
        'H' => '\u{030B}',
        'c' => '\u{0327}',
        'k' => '\u{0328}',
        'r' => '\u{030A}',
        'd' => '\u{0323}',
        'b' => '\u{0331}',
        _ => return None,
    })
}

/// A letter or symbol a command names alone.
fn named(name: &str) -> Option<&'static str> {
    Some(match name {
        "o" => "ø",
        "O" => "Ø",
        "ss" => "ß",
        "ae" => "æ",
        "AE" => "Æ",
        "oe" => "œ",
        "OE" => "Œ",
        "aa" => "å",
        "AA" => "Å",
        "l" => "ł",
        "L" => "Ł",
        "i" => "ı",
        "j" => "ȷ",
        "dh" => "ð",
        "DH" => "Ð",
        "th" => "þ",
        "TH" => "Þ",
        "textasciitilde" => "~",
        "textasciicircum" => "^",
        "textbackslash" => "\\",
        "textbraceleft" => "{",
        "textbraceright" => "}",
        "textendash" => "\u{2013}",
        "textemdash" => "\u{2014}",
        "textquoteright" => "\u{2019}",
        "textquoteleft" => "\u{2018}",
        "textless" => "<",
        "textgreater" => ">",
        "textbar" => "|",
        "textunderscore" => "_",
        "textquotedbl" => "\"",
        "guillemotleft" | "guillemetleft" => "«",
        "guillemotright" | "guillemetright" => "»",
        "ldots" | "dots" | "textellipsis" => "…",
        _ => return None,
    })
}

/// The command starting at `at` (just after its `\`) written into `out`; the index after it.
fn command(chars: &[char], at: usize, out: &mut String) -> usize {
    let Some(&first) = chars.get(at) else {
        return at;
    };
    // An escaped character, unless it is an accent with a letter after it.
    if matches!(
        first,
        '&' | '%' | '$' | '#' | '_' | '{' | '}' | '\\' | ' ' | ','
    ) {
        out.push(match first {
            ',' => ' ',
            c => c,
        });
        return at + 1;
    }
    if !first.is_ascii_alphabetic() {
        if let Some(mark) = accent(first) {
            return accented(chars, at + 1, mark, out);
        }
        out.push(first);
        return at + 1;
    }
    let mut end = at;
    while end < chars.len() && chars[end].is_ascii_alphabetic() {
        end += 1;
    }
    let name: String = chars[at..end].iter().collect();
    // A one-letter accent command takes the letter after it, `\c c` or `\c{c}`.
    if name.len() == 1
        && let Some(mark) = first.is_ascii_alphabetic().then(|| accent(first)).flatten()
        && matches!(chars.get(end), Some(' ' | '{'))
    {
        return accented(chars, end, mark, out);
    }
    // The space after a command's name ends it and is not text.
    let after = if chars.get(end) == Some(&' ') {
        end + 1
    } else {
        end
    };
    if let Some(text) = named(&name) {
        out.push_str(text);
    }
    after
}

/// The letter after an accent command, `e`, `{e}`, ` e` or `{\i}`, with `mark` on it.
fn accented(chars: &[char], mut at: usize, mark: char, out: &mut String) -> usize {
    while chars.get(at) == Some(&' ') {
        at += 1;
    }
    let braced = chars.get(at) == Some(&'{');
    if braced {
        at += 1;
    }
    let letter = match chars.get(at) {
        Some('\\') if matches!(chars.get(at + 1), Some('i')) => {
            at += 2;
            Some('i')
        }
        Some('\\') if matches!(chars.get(at + 1), Some('j')) => {
            at += 2;
            Some('j')
        }
        Some(&c) if c != '}' => {
            at += 1;
            Some(c)
        }
        _ => None,
    };
    if let Some(letter) = letter {
        out.push(letter);
        out.push(mark);
    }
    if braced {
        // The rest of the group, read as it comes; its closing brace is dropped by `plain`.
        while let Some(&c) = chars.get(at) {
            if c == '}' {
                at += 1;
                break;
            }
            out.push(c);
            at += 1;
        }
    }
    at
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn accents_written_in_latex_come_back_as_letters() {
        assert_eq!(plain(r"Traor{\'e}"), "Traoré");
        assert_eq!(plain(r"Traor\'e"), "Traoré");
        assert_eq!(plain(r#"M\"{u}ller"#), "Müller");
        assert_eq!(plain(r"Fran{\c c}ois"), "François");
        assert_eq!(plain(r"Fran\c{c}ois"), "François");
        assert_eq!(plain(r"{\'{\i}}ndice"), "índice");
        assert_eq!(plain(r"Stra{\ss}e"), "Straße");
        assert_eq!(plain(r"S{\o}ren"), "Søren");
        assert_eq!(plain(r"Ni\~{n}o"), "Niño");
        assert_eq!(plain(r"{\^e}tre"), "être");
    }

    #[test]
    fn escapes_braces_and_dashes() {
        assert_eq!(
            plain(r"Islam and the {State} in {Mali}"),
            "Islam and the State in Mali"
        );
        assert_eq!(
            plain(r"Faith \& Power: 50\% of \$"),
            "Faith & Power: 50% of $"
        );
        assert_eq!(plain("45--67"), "45\u{2013}67");
        assert_eq!(plain("a---b"), "a\u{2014}b");
        assert_eq!(plain(r"\emph{Les} mots"), "Les mots");
        assert_eq!(plain("UTF-8 déjà   là"), "UTF-8 déjà là");
        assert_eq!(plain(r"x{\textasciitilde}y"), "x~y");
    }
}
