//! Per-page text-layer readability check (#480): detects PDF text layers that cannot be read
//! (wrong font encoding, garbled earlier OCR, replacement or private-use characters, or letters
//! drawn as vector shapes) so *Correct existing text* and *Translate a text* can advise
//! *Extract text* before anything is sent.
//!
//! Deliberately script-neutral: Latin, Fraktur (including long-s `ſ` and ligatures), Arabic (with
//! vowel marks, tatweel and Arabic-Indic numerals), Cyrillic, Greek, Hebrew, Devanagari,
//! Ethiopic, CJK, and pages of tables and numbers must all pass without warning.

/// Minimum non-whitespace characters before a page's text layer is judged by character and token
/// statistics. Shorter snippets (a lone page number, a running header) are left alone here and
/// caught as missing text or drawn shapes instead.
pub(crate) const MIN_NON_WS_CHARS: usize = 20;

/// Minimum non-numeric tokens before token-level garbage ratios apply.
const MIN_WORD_TOKENS: usize = 10;

/// Minimum non-numeric tokens before single-character fragmentation noise is flagged.
const MIN_FRAGMENT_TOKENS: usize = 25;

/// Returns `true` when `text` looks like a corrupted, badly encoded or heavily garbled PDF text
/// layer rather than readable prose, multilingual text or a table of numbers.
pub(crate) fn is_unreadable_text(text: &str) -> bool {
    let mut non_ws = 0usize;
    let mut corrupt = 0usize;
    let mut weird = 0usize;
    let mut letters = 0usize;
    let mut digits = 0usize;

    for c in text.chars() {
        if c.is_whitespace() {
            continue;
        }
        non_ws += 1;
        if is_corrupt_char(c) {
            corrupt += 1;
        } else if c.is_alphabetic() {
            letters += 1;
        } else if c.is_numeric() {
            digits += 1;
        } else if is_combining_mark(c) || is_common_punct(c) {
            // Normal diacritics, punctuation, currency or table symbols.
        } else {
            weird += 1;
        }
    }

    if non_ws < MIN_NON_WS_CHARS {
        return false;
    }

    // 1. Replacement characters, control codes or Private Use Area code points (broken ToUnicode
    //    or custom CID encoding).
    if corrupt >= 3 && corrupt * 20 >= non_ws {
        return true;
    }

    // 2. Flood of unusual symbols (shifted WinAnsi/MacRoman encoding, dingbats, box noise) or
    //    less than 45% letters and digits overall.
    if (corrupt + weird) * 100 >= non_ws * 15 {
        return true;
    }
    if (letters + digits) * 100 < non_ws * 45 {
        return true;
    }

    // 3. Token-level check: share of non-word tokens (excluding valid numbers/table cells and
    //    pure separators) plus excessive single-character noise in spaced scripts.
    let mut clean_words = 0usize;
    let mut garbled_tokens = 0usize;
    let mut single_char_spaced = 0usize;

    for raw in text.split_whitespace() {
        let trimmed = trim_edge_punct(raw);
        if trimmed.is_empty() {
            // Pure punctuation or table separator (`—`, `|`, `...`).
            continue;
        }
        if is_numeric_or_code_token(trimmed) {
            continue;
        }
        if is_clean_word(trimmed) {
            clean_words += 1;
            let mut chars = trimmed.chars();
            if let (Some(only), None) = (chars.next(), chars.next())
                && !is_cjk_char(only)
            {
                single_char_spaced += 1;
            }
        } else {
            garbled_tokens += 1;
        }
    }

    let non_numeric = clean_words + garbled_tokens;
    if non_numeric >= MIN_WORD_TOKENS && garbled_tokens * 100 >= non_numeric * 30 {
        return true;
    }
    if non_numeric >= MIN_FRAGMENT_TOKENS && single_char_spaced * 100 >= non_numeric * 60 {
        return true;
    }

    false
}

/// Unicode replacement character, non-whitespace control characters, or Private Use Area code
/// points emitted when a PDF lacks a valid `/ToUnicode` map.
fn is_corrupt_char(c: char) -> bool {
    if c == '\u{FFFD}' {
        return true;
    }
    if c.is_control() && !c.is_whitespace() {
        return true;
    }
    matches!(
        c as u32,
        0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD
    )
}

/// Common Unicode combining marks (diacritics, Arabic tashkil, Hebrew niqqud, Indic vowel signs,
/// Ethiopic and CJK marks) that `char::is_alphabetic` excludes.
fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F // Combining Diacritical Marks (Latin, Greek, Cyrillic)
        | 0x0483..=0x0489 // Cyrillic combining
        | 0x0591..=0x05BD | 0x05BF | 0x05C1..=0x05C2 | 0x05C4..=0x05C5 | 0x05C7 // Hebrew
        | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x06DF..=0x06E4 | 0x06E7..=0x06E8 | 0x06EA..=0x06ED // Arabic
        | 0x0711 | 0x0730..=0x074A // Syriac
        | 0x07A6..=0x07B0 // Thaana
        | 0x07EB..=0x07F3 // N'Ko
        | 0x08D3..=0x08E1 | 0x08E3..=0x08FF // Arabic Extended-A
        | 0x0900..=0x0903 | 0x093A..=0x094F | 0x0951..=0x0957 | 0x0962..=0x0963 // Devanagari
        | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E // Thai
        | 0x135D..=0x135F // Ethiopic
        | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F // Combining extensions
        | 0x200C..=0x200F | 0x061C // ZWNJ / ZWJ / directional marks (Arabic/Persian)
        | 0x302A..=0x302F | 0x3099..=0x309A // CJK / Kana marks
    )
}

/// Standard prose, quotation, table, currency and multilingual punctuation.
fn is_common_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '-'
            | '\''
            | '"'
            | '('
            | ')'
            | '['
            | ']'
            | '/'
            | '%'
            | '+'
            | '='
            | '|'
            | '#'
            | '$'
            | '–'
            | '—'
            | '‐'
            | '‑'
            | '‘'
            | '’'
            | '“'
            | '”'
            | '«'
            | '»'
            | '„'
            | '‚'
            | '…'
            | '·'
            | '•'
            | '°'
            | '‰'
            | '±'
            | '×'
            | '÷'
            | '€'
            | '£'
            | '¥'
            | '§'
            | '№'
            | '،'
            | '؛'
            | '؟'
            | 'ـ'
            | '۔'
            | '।'
            | '。'
            | '、'
            | '「'
            | '」'
            | '（'
            | '）'
            | '【'
            | '】'
            | '《'
            | '》'
    )
}

fn trim_edge_punct(token: &str) -> &str {
    token.trim_matches(|c: char| is_common_punct(c))
}

/// A number, date, percentage, currency figure, range or short alphanumeric archival code /
/// ordinal (`1957`, `1,234.50`, `12/05/1948`, `14.2%`, `1er`, `19G`, `p.12`, `N°42`, `f.3v`).
fn is_numeric_or_code_token(token: &str) -> bool {
    let mut digits = 0usize;
    let mut letters = 0usize;
    let mut total = 0usize;

    for c in token.chars() {
        total += 1;
        if c.is_numeric() {
            digits += 1;
        } else if c.is_alphabetic() {
            letters += 1;
        } else if matches!(
            c,
            '.' | ','
                | '-'
                | '–'
                | '—'
                | '/'
                | ':'
                | '%'
                | '‰'
                | '+'
                | '±'
                | '$'
                | '€'
                | '£'
                | '¥'
                | '°'
                | '\''
                | '’'
                | '('
                | ')'
                | '['
                | ']'
                | '='
                | '×'
                | '·'
                | '#'
        ) {
            // Allowed numeric/table formatting.
        } else {
            return false;
        }
    }

    if digits == 0 {
        return false;
    }
    // Pure numeric / formatted figure.
    if letters == 0 {
        return true;
    }
    // Short archival reference, page label, ordinal or unit (`1er`, `2e`, `19G`, `p.12`, `300dpi`).
    total <= 6 && letters <= 3
}

/// Major script families tracked to catch intra-word script corruption (e.g. a broken encoding
/// mixing Latin and Cyrillic/Greek/Arabic inside a single word). Separate words in different
/// scripts on a multilingual page are always allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Latin,
    Arabic,
    Cyrillic,
    Greek,
    Hebrew,
    Devanagari,
    Ethiopic,
    Cjk,
    Other,
}

fn script_of(c: char) -> Script {
    match c as u32 {
        0x0041..=0x024F | 0x1E00..=0x1EFF | 0xFB00..=0xFB06 => Script::Latin,
        0x0370..=0x03FF | 0x1F00..=0x1FFF => Script::Greek,
        0x0400..=0x052F => Script::Cyrillic,
        0x0590..=0x05FF => Script::Hebrew,
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => {
            Script::Arabic
        }
        0x0900..=0x097F => Script::Devanagari,
        0x1200..=0x137F => Script::Ethiopic,
        0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF => Script::Cjk,
        _ => Script::Other,
    }
}

fn is_cjk_char(c: char) -> bool {
    script_of(c) == Script::Cjk
}

/// A word in any script: ≥ 1 letter, only letters, combining marks and word-internal joiners,
/// without mixing unrelated major scripts inside the same token.
fn is_clean_word(token: &str) -> bool {
    let mut letters = 0usize;
    let mut script: Option<Script> = None;

    for c in token.chars() {
        if c.is_alphabetic() {
            letters += 1;
            let s = script_of(c);
            if s != Script::Other {
                match script {
                    None => script = Some(s),
                    Some(prev) if prev != s => return false,
                    _ => {}
                }
            }
        } else if is_combining_mark(c)
            || matches!(c, '\'' | '’' | '-' | '‐' | '‑' | '·' | 'ـ' | '.')
        {
            // Word-internal apostrophe, hyphen, tatweel or abbreviation dot.
        } else {
            return false;
        }
    }

    letters > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_latin_prose_passes() {
        let french = "Le Gouverneur général de l'Afrique occidentale française a l'honneur \
                      d'informer les chefs de circonscription que le recensement annuel de \
                      1957 aura lieu au mois de mars, conformément à la circulaire n° 14.";
        assert!(!is_unreadable_text(french));
    }

    #[test]
    fn arabic_with_diacritics_and_numerals_passes() {
        let arabic = "بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ — كَتَبَ الإِمَامُ مُحَمَّدُ بْنُ أَحْمَدَ \
                      فِي سَنَةِ ١٣٧٦ هـ، رِسَالَةً إِلَى أَهْلِ تِمْبُكْتُو وَسِيغُو؛ وَذَكَرَ فِيهَا \
                      شُؤُونَ المَدْرَسَةِ وَالتَّعْلِيمِ وَالقَضَاءِ.";
        assert!(!is_unreadable_text(arabic));
    }

    #[test]
    fn fraktur_with_long_s_and_ligatures_passes() {
        let fraktur = "Die Geſchichte der deutſchen Kolonialverwaltung in Ostafrika umfaſst \
                       zahlreiche Berichte, Verträge und amtliche Bekanntmachungen. „Es iſt \
                       erforderlich“, heißt es in der Denkschrift von 1908, „daß die Straßen \
                       und öffentlichen Wege ordentlich unterhalten werden.“";
        assert!(!is_unreadable_text(fraktur));
    }

    #[test]
    fn page_of_tables_and_numbers_passes() {
        let table = "Cercle | Population | Impôt (fr.) | Recettes 1948 | Part (%)\n\
                     Bamako | 124,580 | 1,450,200.50 | 12/05/1948 | 14.2%\n\
                     Ségou  |  98,310 |   980,450.00 | 18/05/1948 | 11.8%\n\
                     Mopti  |  87,640 |   812,100.75 | 22/05/1948 |  9.5%\n\
                     Total  | 310,530 | 3,242,751.25 | N°12 / 19G | 35.5%";
        assert!(!is_unreadable_text(table));
    }

    #[test]
    fn bilingual_french_and_arabic_page_passes() {
        let mixed = "Bulletin officiel — نشرة رسمية — Dakar, 1957.\n\
                     Les écoles franco-arabes accueillent les élèves chaque matin. \
                     المدارس العربية الفرنسية تستقبل التلاميذ كل صباح.";
        assert!(!is_unreadable_text(mixed));
    }

    #[test]
    fn replacement_characters_and_pua_warn() {
        let replacement = "Le \u{FFFD}\u{FFFD}\u{FFFD}ouverneur \u{FFFD}\u{FFFD}énéral \
                           d\u{FFFD}AOF \u{FFFD}\u{FFFD}\u{FFFD} 1957 \u{FFFD}\u{FFFD}.";
        assert!(is_unreadable_text(replacement));

        let pua = "\u{E001}\u{E002}\u{E003}\u{E004} \u{E005}\u{E006}\u{E007} \
                   \u{E008}\u{E009}\u{E00A}\u{E00B} \u{E00C}\u{E00D}\u{E00E}\u{E00F} \
                   \u{E010}\u{E011}\u{E012}\u{E013} \u{E014}\u{E015}\u{E016}";
        assert!(is_unreadable_text(pua));
    }

    #[test]
    fn shifted_encoding_and_bad_ocr_warn() {
        let shifted = "!\"#$%&'()*+,-./ 0123456789 :;<=>?@ [\\]^_` {|}~ #$@%^&*! ~`\\<>?@";
        assert!(is_unreadable_text(shifted));

        let bad_ocr = "r3p0rt5 m4n#sc w@rd$ b#d_1 x^y&z q!w@e t0k3n5 l1k3_0 a$b%c \
                       d#e@f g^h&i j!k*l m@n#o p$q%r";
        assert!(is_unreadable_text(bad_ocr));

        let fragmented = "i l r n a e t o s l i c r n e a i o s t l r n e a i o s t l";
        assert!(is_unreadable_text(fragmented));
    }
}
