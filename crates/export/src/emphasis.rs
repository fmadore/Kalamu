//! Words a model wrote between Markdown's emphasis marks, read the same way wherever a text is
//! set with its formatting: the review (`src/lib/apparatus.ts`, `emphasised`, whose rule this
//! is) and the Word file. The stored text keeps its marks; this only says where they are.

/// What a stretch of a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    /// Text as written.
    Plain,
    /// An emphasis mark (`*`, `__`): part of the text, not shown where the words are set.
    Mark,
    /// Words between single marks: italics.
    Italic,
    /// Words between double or triple marks: bold.
    Bold,
}

/// One stretch of a line; the stretches of a line, joined, are the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stretch<'a> {
    pub text: &'a str,
    pub kind: Emphasis,
}

/// A line cut at its emphasis: `*` or `_` once for italics, twice or three times for bold.
/// Only marks in pairs on the line, wrapping whole words, count: an asterisk or underscore
/// inside a word ("snake_case", "M*** Dupont", "3*4"), one beside a space ("2 * 3"), one alone
/// (a footnote mark) or around HTML (a table's cells) stays as written.
pub fn emphasised(line: &str) -> Vec<Stretch<'_>> {
    let mut out = Vec::new();
    let mut plain_from = 0;
    let mut at = 0;
    while at < line.len() {
        let Some((mark, words_end)) = pair_at(line, at) else {
            at += line[at..].chars().next().map_or(1, char::len_utf8);
            continue;
        };
        if at > plain_from {
            out.push(stretch(&line[plain_from..at], Emphasis::Plain));
        }
        let kind = if mark == 1 {
            Emphasis::Italic
        } else {
            Emphasis::Bold
        };
        out.push(stretch(&line[at..at + mark], Emphasis::Mark));
        out.push(stretch(&line[at + mark..words_end], kind));
        out.push(stretch(&line[words_end..words_end + mark], Emphasis::Mark));
        at = words_end + mark;
        plain_from = at;
    }
    if plain_from < line.len() || out.is_empty() {
        out.push(stretch(&line[plain_from..], Emphasis::Plain));
    }
    out
}

fn stretch(text: &str, kind: Emphasis) -> Stretch<'_> {
    Stretch { text, kind }
}

/// An emphasised stretch opening at `at`: its mark's length in bytes and where its words end.
fn pair_at(line: &str, at: usize) -> Option<(usize, usize)> {
    let rest = &line[at..];
    let sign = rest.chars().next().filter(|c| matches!(c, '*' | '_'))?;
    if line[..at].chars().next_back().is_some_and(in_a_word) {
        return None;
    }
    // Both marks are one byte, so a count of them is a length.
    let mark = rest.chars().take_while(|&c| c == sign).count();
    if mark > 3 {
        return None;
    }
    let words = &rest[mark..];
    if words.chars().next().is_none_or(beside_a_mark) {
        return None;
    }
    let closing = &rest[..mark];
    let mut before = None;
    for (i, c) in words.char_indices() {
        if matches!(c, '<' | '>') {
            return None;
        }
        if before.is_some_and(|b| !beside_a_mark(b))
            && words[i..].starts_with(closing)
            && !words[i + mark..].chars().next().is_some_and(in_a_word)
        {
            return Some((mark, at + mark + i));
        }
        before = Some(c);
    }
    None
}

/// A letter, a digit or another mark: beside one, a mark is part of a word, not around it.
fn in_a_word(c: char) -> bool {
    c.is_alphabetic() || c.is_numeric() || matches!(c, '*' | '_')
}

/// A space or another mark: what the words between two marks neither open nor end with.
fn beside_a_mark(c: char) -> bool {
    c.is_whitespace() || matches!(c, '*' | '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line as it reads once its emphasis is set: the marks that count taken out.
    fn without_marks(line: &str) -> String {
        emphasised(line)
            .into_iter()
            .filter(|s| s.kind != Emphasis::Mark)
            .map(|s| s.text)
            .collect()
    }

    /// Italics between slashes and bold between brackets, as `apparatus.test.ts` shows them.
    fn shown(line: &str) -> String {
        emphasised(line)
            .into_iter()
            .map(|s| match s.kind {
                Emphasis::Mark => String::new(),
                Emphasis::Italic => format!("/{}/", s.text),
                Emphasis::Bold => format!("[[{}]]", s.text),
                Emphasis::Plain => s.text.to_string(),
            })
            .collect()
    }

    #[test]
    fn words_between_marks_are_italic_or_bold() {
        assert_eq!(shown("*Dakar, le 3 mai 1957*"), "/Dakar, le 3 mai 1957/");
        assert_eq!(
            shown("La **réunion** s’est tenue à Porto-Novo."),
            "La [[réunion]] s’est tenue à Porto-Novo."
        );
        assert_eq!(
            shown("**Art. 3.** — Le présent arrêté sera publié au _Journal officiel_."),
            "[[Art. 3.]] — Le présent arrêté sera publié au /Journal officiel/."
        );
        assert_eq!(shown("***Avis***"), "[[Avis]]");
        assert_eq!(
            emphasised("*Dakar*"),
            [
                stretch("*", Emphasis::Mark),
                stretch("Dakar", Emphasis::Italic),
                stretch("*", Emphasis::Mark)
            ]
        );
    }

    #[test]
    fn every_character_is_kept() {
        for line in [
            "Lu dans *Paris-Dakar*, le **4 mai**.",
            "2 * 3 * 4 = 24",
            "",
            "**",
        ] {
            let joined: String = emphasised(line).into_iter().map(|s| s.text).collect();
            assert_eq!(joined, line);
        }
        assert_eq!(
            without_marks("Lu dans *Paris-Dakar*, le **4 mai**."),
            "Lu dans Paris-Dakar, le 4 mai."
        );
    }

    #[test]
    fn a_mark_that_is_part_of_the_page_stays_as_written() {
        for line in [
            "Voir la note* en bas de page.",
            "* Rapport du commandant de cercle.",
            "le décret* du 4 mai et l’arrêté* du 5",
            "M*** Dupont, instituteur",
            "2 * 3 * 4 = 24",
            "3*4*5",
            "fichier_des_cercles_1957",
            "la variable cercle_id et nom_du_chef",
            "<tr><td>*</td><td>*</td></tr>",
            "**",
            "****Avis****",
            "Une page sans marques.",
        ] {
            assert_eq!(shown(line), line);
        }
    }
}
