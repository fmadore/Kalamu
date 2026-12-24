//! Where a line of text may be cut: at its spaces, and within what stands between two of them
//! only when that is too long, in a script written without spaces between its words (Chinese,
//! Japanese, Thai, Lao, Khmer, Myanmar, Tibetan).

use kalamu_core::timed::unspaced;
use unicode_segmentation::UnicodeSegmentation;

/// A piece of a line that is never cut, and whether a space comes before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Piece<'a> {
    pub text: &'a str,
    pub spaced: bool,
}

/// The pieces of `text` in order: what stands between two spaces, cut further where it takes
/// more room than `most` and its script lets it be. No dictionary says where a word of such a
/// script ends, so one may be cut in two, but never between a letter and its marks, nor so that
/// a closing sign or a small letter begins what follows.
pub(crate) fn pieces(text: &str, most: usize) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let mut from = 0;
        let mut spaced = true;
        if room(word) > most {
            for (at, unit) in word.split_word_bound_indices() {
                if word[from..at]
                    .chars()
                    .next_back()
                    .is_some_and(|before| may_cut(before, unit))
                {
                    out.push(Piece {
                        text: &word[from..at],
                        spaced,
                    });
                    (from, spaced) = (at, false);
                }
            }
        }
        out.push(Piece {
            text: &word[from..],
            spaced,
        });
    }
    out
}

/// The room `text` takes on a line, in letters of the Latin alphabet: a Chinese character, a
/// kana or a Korean syllable takes that of two.
pub(crate) fn room(text: &str) -> usize {
    text.chars().map(|c| if wide(c) { 2 } else { 1 }).sum()
}

fn wide(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{115F}'
        | '\u{2E80}'..='\u{A4CF}'
        | '\u{AC00}'..='\u{D7A3}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FE30}'..='\u{FE6F}'
        | '\u{FF00}'..='\u{FF60}'
        | '\u{FFE0}'..='\u{FFE6}'
        | '\u{20000}'..='\u{3FFFD}'
    )
}

/// Whether a line may end after `before` and go on with `after`.
fn may_cut(before: char, after: &str) -> bool {
    let Some(first) = after.chars().next() else {
        return false;
    };
    // Tibetan ends each syllable with a mark, and is cut after one alone.
    if matches!(before, '\u{0F00}'..='\u{0FFF}') {
        return matches!(before, '\u{0F0B}' | '\u{0F0D}' | '\u{0F0E}' | '\u{0F14}')
            && !ends_a_line(first);
    }
    (unspaced(before) || unspaced(first))
        && !starts_a_line(before)
        && !ends_a_line(first)
        // A Myanmar consonant with this mark closes the syllable before it.
        && !after.contains('\u{103A}')
}

/// Signs and letters that belong with what comes after them: opening brackets and quotation
/// marks, the Thai and Lao vowels written before their consonant, and the Khmer and Myanmar
/// signs that tie two consonants.
fn starts_a_line(c: char) -> bool {
    matches!(
        c,
        '(' | '[' | '{' | '«' | '‹' | '“' | '‘' | '「' | '『' | '（' | '［' | '｛' | '〈'
            | '《' | '【' | '〔' | '〖' | '〘' | '〝' | '｢' | '¥' | '￥' | '$' | '＄'
            | '\u{0E40}'..='\u{0E44}' | '\u{0EC0}'..='\u{0EC4}' | '\u{17D2}' | '\u{1039}'
    )
}

/// Signs and letters that belong with what comes before them: closing brackets and quotation
/// marks, stops, repetition and length marks, small kana, and the Thai and Lao vowels and marks
/// written after their consonant.
fn ends_a_line(c: char) -> bool {
    matches!(
        c,
        ')' | ']' | '}' | '»' | '›' | '”' | '’' | '」' | '』' | '）' | '］' | '｝' | '〉'
            | '》' | '】' | '〕' | '〗' | '〙' | '〟' | '｣'
            | ',' | '.' | ';' | ':' | '!' | '?' | '%' | '…' | '‥'
            | '、' | '。' | '，' | '．' | '；' | '：' | '！' | '？' | '％' | '・' | '･' | '｡' | '､'
            | '々' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | 'ー' | 'ｰ' | '〜' | '～' | '゛' | '゜'
            | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ'
            | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ'
            | '\u{0E2F}'..='\u{0E3A}' | '\u{0E45}'..='\u{0E4E}'
            | '\u{0EAF}'..='\u{0EBD}' | '\u{0EC6}'..='\u{0ECE}'
            | '\u{0F0B}' | '\u{0F0D}' | '\u{0F0E}'
            | '\u{104A}' | '\u{104B}'
            | '\u{17D4}'..='\u{17DA}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(text: &str, most: usize) -> Vec<&str> {
        pieces(text, most).iter().map(|p| p.text).collect()
    }

    #[test]
    fn a_line_is_cut_at_its_spaces_alone_while_its_words_fit() {
        assert_eq!(
            cut("Dakar, aujourd’hui le 3-4 mai", 10),
            ["Dakar,", "aujourd’hui", "le", "3-4", "mai"]
        );
        assert_eq!(cut("今日は いい天気", 10), ["今日は", "いい天気"]);
        assert!(pieces("a b", 10).iter().all(|p| p.spaced));
    }

    #[test]
    fn japanese_is_cut_between_its_characters_but_not_before_a_stop_or_a_small_letter() {
        let line = "「学校って、アメリカのKalamu。」";
        let pieces = pieces(line, 4);
        assert_eq!(
            pieces.iter().map(|p| p.text).collect::<Vec<_>>(),
            ["「学", "校っ", "て、", "アメリカ", "の", "Kalamu。」"]
        );
        assert!(pieces[0].spaced && pieces[1..].iter().all(|p| !p.spaced));
    }

    #[test]
    fn a_thai_letter_keeps_its_vowels_and_its_marks() {
        // Written before their consonant, above it and after it.
        assert_eq!(cut("เรียนน้ำ", 2), ["เรี", "ย", "น", "น้ำ"]);
    }

    #[test]
    fn a_wide_character_takes_the_room_of_two() {
        assert_eq!(
            (room("Dakar"), room("東京"), room("서울"), room("ไทย")),
            (5, 4, 4, 3)
        );
    }
}
