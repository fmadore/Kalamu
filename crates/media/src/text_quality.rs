//! Per-page text-layer readability check (#480): detects PDF text layers that cannot be read
//! (wrong font encoding, garbled earlier OCR, replacement or private-use characters, or letters
//! drawn as vector shapes) so *Correct existing text* and *Translate a text* can advise
//! *Extract text* before anything is sent.
//!
//! Deliberately script-neutral: Latin, Fraktur (including long-s `ſ` and ligatures), Arabic (with
//! vowel marks, tatweel and Arabic-Indic numerals), every other script, and pages of tables and
//! numbers must all pass without warning. The marks and signs of each are those Unicode gives it,
//! never a list kept here. What only some scripts can show is in [`words`]: letters out of their
//! place in a word, and words run together.

use kalamu_core::alphabets::{Alphabet, alphabet_of};
use kalamu_core::letters::{joined, unseen};
use kalamu_core::timed::unspaced;
use unicode_script::{Script, UnicodeScript};

pub(crate) mod words;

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
    // With their marks, which are more than half of a page in Burmese.
    let mut letters = 0usize;
    let mut digits = 0usize;
    // The signs of a row after its first one, which say no more than it does.
    let mut in_rows = 0usize;
    let mut last = ' ';

    for c in text.chars() {
        if c.is_whitespace() {
            continue;
        }
        non_ws += 1;
        if c == last && is_filler(c) {
            in_rows += 1;
            continue;
        }
        last = c;
        if is_corrupt_char(c) {
            corrupt += 1;
        } else if c.is_alphabetic() || is_mark(c) {
            letters += 1;
        } else if c.is_numeric() {
            digits += 1;
        } else if is_common_punct(c) || is_of_a_script(c) {
            // Normal punctuation, currency or table symbols.
        } else {
            weird += 1;
        }
    }

    if non_ws < MIN_NON_WS_CHARS {
        return false;
    }
    let shown = non_ws - in_rows;

    // 1. Replacement characters, control codes or Private Use Area code points (broken ToUnicode
    //    or custom CID encoding).
    if corrupt >= 3 && corrupt * 20 >= shown {
        return true;
    }

    // 2. Flood of unusual symbols (shifted WinAnsi/MacRoman encoding, dingbats, box noise) or
    //    less than 45% letters and digits overall.
    if (corrupt + weird) * 100 >= shown * 15 {
        return true;
    }
    if (letters + digits) * 100 < shown * 45 {
        return true;
    }

    // 3. Token-level check: share of non-word tokens (excluding valid numbers/table cells and
    //    pure separators) plus excessive single-character noise in spaced scripts.
    let mut clean_words = 0usize;
    let mut garbled_tokens = 0usize;
    let mut single_char_spaced = 0usize;

    for raw in text.split(|c: char| c.is_whitespace() || is_of_a_script(c)) {
        let trimmed = trim_edge_punct(raw);
        if trimmed.chars().all(is_filler) {
            // Pure punctuation, table separator or room for an answer (`—`, `|`, `...`, `____`).
            continue;
        }
        if is_numeric_or_code_token(trimmed) {
            continue;
        }
        if is_clean_word(trimmed) || is_clean_phrase(trimmed) {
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

    // 4. Words of good letters that are not the page's.
    words::misspelt(text) || words::run_together(text)
}

/// Unicode replacement character, non-whitespace control characters, or Private Use Area code
/// points emitted when a PDF lacks a valid `/ToUnicode` map.
fn is_corrupt_char(c: char) -> bool {
    if matches!(c, '\u{FFFD}'..='\u{FFFF}') {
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

/// An accent or a vowel sign, of any script, or what shows nothing, such as a mark of direction.
fn is_mark(c: char) -> bool {
    joined(c) || c == '\u{061C}'
}

/// Whether `c` is a sign that some scripts have for themselves (`።`, `།`, `、`), or the wide form
/// that Chinese and Japanese give a common one (`，`). It often stands between two words with no
/// space beside it.
fn is_of_a_script(c: char) -> bool {
    if c.is_alphanumeric() || is_mark(c) {
        return false;
    }
    let scripts = c.script_extension();
    let of_any = scripts.is_common() || scripts.is_inherited() || scripts.is_empty();
    // The `·` that Latin has too stands inside a word.
    matches!(c, '\u{FF01}'..='\u{FF65}') || !of_any && !scripts.contains_script(Script::Latin)
}

/// A sign set in a row to lead the eye from a title to its page number, to leave room for an answer
/// or to part two texts.
fn is_filler(c: char) -> bool {
    matches!(
        c,
        '.' | '…' | '‥' | '⋯' | '·' | '・' | '_' | '-' | '–' | '—' | '*' | '='
    )
}

/// Standard prose, quotation, table and currency punctuation, which any script may use.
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
    )
}

fn trim_edge_punct(token: &str) -> &str {
    token.trim_matches(|c: char| is_common_punct(c) || unseen(c))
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

/// The alphabet of a letter, to catch a word broken by a bad encoding, which mixes Latin and
/// Cyrillic, Greek or Arabic. Separate words in different ones on a multilingual page are always
/// allowed, and so are Chinese characters beside Japanese or Korean ones in a word, and the letters
/// that only Romanian has beside other Latin ones.
fn family(c: char) -> Option<Alphabet> {
    match alphabet_of(c) {
        Some(Alphabet::Japanese | Alphabet::Korean) => Some(Alphabet::Chinese),
        Some(Alphabet::Romanian) => Some(Alphabet::Latin),
        Some(Alphabet::Other) => None,
        known => known,
    }
}

fn is_cjk_char(c: char) -> bool {
    family(c) == Some(Alphabet::Chinese)
}

/// A word in any script: ≥ 1 letter, only letters, combining marks and word-internal joiners,
/// without the same mark twice on a letter, nor unrelated major scripts inside the same token.
fn is_clean_word(token: &str) -> bool {
    let mut letters = 0usize;
    let mut alphabet: Option<Alphabet> = None;
    let mut last = None;

    for c in token.chars() {
        if last.replace(c) == Some(c) && is_mark(c) && !unseen(c) {
            return false;
        }
        if c.is_alphabetic() {
            letters += 1;
            let its_own = family(c);
            if its_own.is_some() && alphabet.is_some() && its_own != alphabet {
                return false;
            }
            alphabet = alphabet.or(its_own);
        } else if is_mark(c) || matches!(c, '\'' | '’' | '-' | '‐' | '‑' | '·' | '.' | ':') {
            // Word-internal apostrophe, hyphen, abbreviation dot, or the colon that some languages
            // write a long vowel with.
        } else {
            return false;
        }
    }

    letters > 0
}

/// A part of a sentence in a script that puts no space between two words, as most of its letters
/// are: in Chinese or in Thai, its figures, its commas and the names it has in other letters stand
/// among its words, but no sign that text does not have.
fn is_clean_phrase(token: &str) -> bool {
    let (mut letters, mut of_the_script) = (0, 0);
    for c in token.chars() {
        if c.is_alphabetic() || is_mark(c) {
            letters += 1;
            of_the_script += usize::from(unspaced(c));
        } else if !c.is_numeric() && !is_common_punct(c) {
            return false;
        }
    }
    of_the_script * 2 > letters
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

    /// Texts in the scripts whose marks, whose signs or whose lack of spaces are their own: from the
    /// Universal Declaration of Human Rights, but for the Hebrew and the Arabic.
    const SCRIPTS: [&str; 18] = [
        // Amharic, with the sign that stands for a space.
        "የሰው፡ልጅ፡ሁሉ፡ሲወለድ፡ነጻና፡በክብርና፡በመብትም፡እኩልነት፡ያለው፡ነው።፡የተፈጥሮ፡ማስተዋልና፡ሕሊና፡ስላለው",
        // Bengali, Tamil, Telugu, Kannada, Malayalam and Sinhala.
        "যেহেতু মানব পরিবারের সকল সদস্যের সমান ও অবিচ্ছেদ্য অধিকারসমূহ এবং সহজাত মর্যাদার স্বীকৃতি",
        "மனிதக் குடும்பத்தினைச் சேர்ந்த யாவரதும் உள்ளார்ந்த மரியாதையையும், அவர்கள் யாவரதும் சமமான",
        "మానవకుటంబమునందలి వ్యక్తులందరికిని గల ఆజన్మసిద్ధమైన ప్రతిపత్తిని, అనన్యాక్రాంతములగు",
        "ಮಾನವ ಕುಟುಂಬದ ಸಮಸ್ತ ಸದಸ್ಯರ ಸಹಜ ಗೌರವವನ್ನೂ ಸಮಾನವೂ ಅನನ್ಯಹಾರ್ಯವೂ ಆದ ಹಕ್ಕುಗಳನ್ನು",
        "മനുഷ്യ സമുദായത്തിന്റെ ജന്മസിദ്ധമായ അന്തസ്സും സമാവകാശവും ലോകത്തില്‍ സ്വാതന്ത്ര്യം, നീതി",
        "ලෝකයේ පවත්නා නිදහස, යුක්තිය සහ සාමය යන්නෙහි පදනම මිනිස් පවුලේ සියලු දෙනාගේ ම සහජ ගරුත්වය",
        // Burmese, Khmer, Lao and Tibetan.
        "လူခပ်သိမ်း၏ မျိုးရိုးဂုဏ်သိက္ခာနှင့်တကွ လူတိုင်းအညီအမျှခံစားခွင့်ရှိသည့် အခွင့်အရေးများကို၊",
        "ដោយយល់ឃើញថា ការទទួលស្គាល់សេចក្ដីថ្លៃថ្នូរជាប់ពីកំណើត និងសិទ្ធិស្មើភាពគ្នា និងសិទ្ធិមិនអាច",
        "ດ້ວຍເຫດວ່າ: ການຮັບຮູ້ກຽດຕິສັກອັນມີປະຈຳຢູ່ຕົວບຸກຄົນໃນວົງສະກຸນຂອງມະນຸດທຸກໆຄົນ ແລະ ການຮັບຮູ້ສິດ",
        "འགྲོ་བ་མིའི་ཁྱིམ་ཚང་ཁག་གི་ནང་མི་ཡོངས་ལ་རང་བཞིན་ཉིད་ནས་ཡོད་པའི་ཆེ་མཐོངས་དང་འདྲ་མཉམ།",
        // Chinese with its own signs, then with ours, figures and names; Japanese and Thai.
        "鉴于对人权的无视和侮蔑已发展为野蛮暴行，这些暴行玷污了人类的良心、已被宣布为最高愿望。",
        "1948年12月10日,联合国大会在巴黎(Paris)通过了《世界人权宣言》,UNESCO随后发表了各种译本.",
        "第1条すべての人間は、生れながらにして自由であり、かつ、尊厳と権利とについて平等である。",
        "ข้อ1:มนุษย์ทั้งหลายเกิดมามีอิสระและเสมอภาคกันในเกียรติศักดิ์(dignity)และสิทธิ",
        // Hebrew, whose hyphen is its own, and Arabic with no space after its comma.
        "ויאמר אלהים יהי־אור ויהי־אור וירא אלהים את־האור כי־טוב",
        "القاهرة،تونس،فاس،تمبكتو،سيغو،كانو،أغاديس،نواكشوط،دكار،باماكو",
        // A Zapotec language, which writes a long vowel with a colon.
        "Zi'cy na:a dignidaa deree'ch nah x:te:e' ra'ta' bu:unny gax:lyuh nih na:a que'ihty zi:e'd",
    ];

    #[test]
    fn each_script_has_its_marks_and_its_signs() {
        let named = |page: &dyn Fn(&str) -> String| -> Vec<&str> {
            let texts = SCRIPTS.into_iter();
            texts.filter(|t| is_unreadable_text(&page(t))).collect()
        };
        let page = |text: &str| [text; 12].join("\n");
        assert_eq!(named(&page), [""; 0]);
        // One sign in ten that no text has there: each is named.
        let spoilt = |text: &str| -> String {
            let page = page(text);
            let signs = page.chars().enumerate();
            signs
                .map(|(n, c)| if n % 10 == 4 { '^' } else { c })
                .collect()
        };
        assert_eq!(named(&spoilt), SCRIPTS);
    }

    #[test]
    fn accents_read_as_chinese_characters_warn() {
        // UTF-8 taken for the encoding of a Chinese system.
        let french = "Les 茅l猫ves de l'茅cole m茅dicale ont 茅t茅 pr茅sent茅s 脿 la d茅l茅gation du \
                      minist猫re, o霉 le secr茅taire g茅n茅ral a rappel茅 l'int茅r锚t des 茅tudes.";
        assert!(is_unreadable_text(french));
    }

    #[test]
    fn a_mark_stands_once_on_its_letter() {
        // Nepali and Odia, as two journals in open access give them.
        for doubled in [
            "सुुब्बाा नवरााज मुुन्धुुमवााद धर्मम अर्गाानिक पद्धतिबीीचकोो तुुलनाात्मक अध्ययन सिलसिलाा \
             अनुुसन्धाान श्रृृङ््खलाा विरााटनगर नेेपााल उद्धरण सााइटेेसन योो लेेख आवश्यक",
            "ଗବେଷଣାାତ୍ମକ ପତ୍ରିିକାା ପଣ୍ଡୁୁମ୍ ବିିହଙ୍ଗାାବଲୋୋକନ ଅଧ୍ୟାାପକ ମାାନବ ସମ୍ବବଳ ବିିକାାଶ ମହିିଳାା ଉଚ୍ଚ \
             ମାାଧ୍ୟମିିକ ବିିଦ୍ୟାାଳୟ ଗୋୋବିିନ୍ଦପୁୁର ସାାରାଂଂଶ ଭାାରତର ଏକ ବିିଶିିଷ୍ଟ",
        ] {
            assert!(is_unreadable_text(doubled), "{doubled}");
        }
    }

    #[test]
    fn a_page_may_hold_chinese_and_english() {
        let page = "Individual patient data were rebuilt from the published survival curves, as \
                    others did before us (Guyot, 2012).\n\
                    表1中的“k”栏为时间点的编号,共20个。\n\
                    安慰剂组的数据提取方法相同(见表3)。\n\
                    治疗组共有120例,对照组共有118例。\n\
                    随访时间为24个月,中位数为15个月。\n\
                    各组的事件数见表2,其中包括失访者。\n\
                    风险比为0.72(95%可信区间0.58-0.89)。\n\
                    两组患者的年龄与性别构成相似(P=0.35)。\n\
                    全部分析均使用R软件(3.2版)完成。";
        assert!(!is_unreadable_text(page));
    }

    #[test]
    fn a_row_of_dots_or_a_blank_to_fill_in_is_one_sign() {
        let dots = ". ".repeat(30);
        let contents = ["背景", "目的", "論文の構成", "関連研究", "評価方法", "考察"]
            .map(|title| format!("第1章 {title} {dots}12"));
        assert!(!is_unreadable_text(&contents.join("\n")));
        let form = ["Nom", "Prénoms", "Village", "Canton", "Cercle", "Religion"]
            .map(|asked| format!("{asked} : {} {}", "_".repeat(40), ".".repeat(40)));
        assert!(!is_unreadable_text(&form.join("\n")));
        // Dots or question marks where the words were: nothing can be read.
        for lost in [".", "?"] {
            let page = [5, 4, 7, 2, 6].map(|long| lost.repeat(long)).join(" ");
            assert!(is_unreadable_text(&page), "{lost}");
        }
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
