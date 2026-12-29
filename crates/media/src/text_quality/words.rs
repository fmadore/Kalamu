//! Words made of good letters that are not the page's: those of a font that names other letters
//! than it draws, those of an Arabic text taken from its last letter, and those written without
//! the space between them. The letters say nothing of it, only where they stand in their words.

use std::collections::HashSet;

use kalamu_core::alphabets::Alphabet;
use kalamu_core::direction::right_to_left;
use kalamu_core::letters::{joined, unseen};
use unicode_script::{Script, UnicodeScript};

use super::{family, is_corrupt_char};

/// A word of more letters than this is several words. Of the languages the Universal Declaration
/// of Human Rights is in, and which set their words apart, Greenlandic has the longest: up to about
/// one letter in seven of a page stands in such a word, and one in twenty in any other language.
const LONGEST: usize = 30;

/// The words of `text`, each with its marks.
pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphabetic() && !joined(c))
        .filter(|word| !word.is_empty())
}

/// Whether `c` is a letter that only ends a word: two of Arabic, and the form that five of Hebrew
/// take there.
pub(crate) fn ends_a_word(c: char) -> bool {
    matches!(c, 'ة' | 'ى' | 'ך' | 'ם' | 'ן' | 'ף' | 'ץ')
}

/// Whether `word` begins with an accent or a vowel sign, which only a letter before it can carry.
fn begins_with_a_mark(word: &str) -> bool {
    word.starts_with(|c| joined(c) && !unseen(c)) && word.contains(|c| !joined(c))
}

/// Whether `c` is a code that Unicode has given to no character.
fn of_no_character(c: char) -> bool {
    c.script() == Script::Unknown && !is_corrupt_char(c)
}

/// Whether the words of a page have letters or signs where no word has them:
/// - for one word in ten, a mark at its beginning or a code of no character. A page that reads
///   well has one for fifteen at the most, where a sign was mistyped;
/// - on a page read from the right, a letter that only ends a word anywhere else, in one of four of
///   those that have such a letter. A page that reads well has one in twelve at the most, where a
///   space was forgotten.
pub(super) fn misspelt(text: &str) -> bool {
    // Uyghur, Kazakh and Kurdish, which have `ە` among their vowels, may have `ى` too.
    let vowel = text.contains('ە');
    let (mut all, mut from_the_right) = (0, 0);
    let mut impossible = text.chars().filter(|c| of_no_character(*c)).count();
    // Each word once: a font may name `ﷺ` by the words it stands for, without their spaces, and
    // a page hold it many times.
    let mut known = HashSet::new();
    for word in words(text) {
        all += 1;
        impossible += usize::from(begins_with_a_mark(word));
        if right_to_left(word) {
            from_the_right += 1;
            known.insert(word);
        }
    }
    if impossible > 2 && impossible * 10 >= all {
        return true;
    }
    let (mut inside, mut at_the_end) = (0, 0);
    for word in known {
        // The Quran writes `ىٰ` for a long vowel, inside a word too.
        let word = word.replace("ى\u{670}", "ا");
        let mut letters: Vec<char> = word.chars().filter(|c| !joined(*c)).collect();
        letters.retain(|c| !(vowel && *c == 'ى'));
        let last = letters.pop();
        if letters.into_iter().any(ends_a_word) {
            inside += 1;
        } else if last.is_some_and(ends_a_word) {
            at_the_end += 1;
        }
    }
    // A few words quoted in a page in another alphabet do not make it one that cannot be read.
    from_the_right * 10 >= all * 3 && inside > 2 && inside * 4 >= inside + at_the_end
}

/// Whether a fifth of a page's letters stand in words too long to be one.
pub(super) fn run_together(text: &str) -> bool {
    let (mut all, mut long, mut many) = (0, 0, 0);
    for word in words(text) {
        let letters = word.chars().filter(|c| set_apart(*c)).count();
        all += letters;
        if letters > LONGEST {
            long += letters;
            many += 1;
        }
    }
    many > 2 && long * 5 >= all
}

/// Whether `c` is a letter of an alphabet whose words a space sets apart, as it does not those of
/// Thai or Chinese.
fn set_apart(c: char) -> bool {
    use Alphabet::{Arabic, Cyrillic, Greek, Hebrew, Latin};
    !joined(c) && matches!(family(c), Some(Latin | Greek | Cyrillic | Arabic | Hebrew))
}

#[cfg(test)]
mod tests {
    use crate::text_quality::is_unreadable_text;

    /// A sentence on the teaching of Arabic, as a word processor writes it.
    const ARABIC: &str = "مجلة علوم التربية والثقافة العربية، العدد الأول: دروس في تاريخ العلوم \
                          والنصوص الدينية من المدرسة الابتدائية إلى الجامعة، وصورة الجمهورية في \
                          الكتب المطبوعة على نفقة الجمعية الإسلامية منذ القرن الماضي.";

    /// `text` in a font made before Unicode, which names the `و` that joins the letter before it
    /// `ى`, and `ة` `ت`: the first page of a journal in open access reads so.
    fn misnamed(text: &str) -> String {
        let mut out = String::new();
        let mut before = ' ';
        for c in text.chars() {
            // The letters that no other joins after them.
            let alone = !before.is_alphabetic() || "اأإآدذرزوةى".contains(before);
            out.push(match c {
                'و' if !alone => 'ى',
                'ة' => 'ت',
                c => c,
            });
            before = c;
        }
        out
    }

    #[test]
    fn letters_that_end_a_word_stand_there() {
        assert!(!is_unreadable_text(ARABIC));
        let named = misnamed(ARABIC);
        assert!(named.contains("علىم التربيت"), "{named}");
        assert!(is_unreadable_text(&named));
        // As a file that has them from the left gives them, when their places cannot be read.
        let reversed: String = ARABIC.chars().rev().collect();
        assert!(is_unreadable_text(&reversed));
        let hebrew = "בראשית ברא אלהים את השמים ואת הארץ והארץ היתה תהו ובהו וחשך על פני תהום \
                      ורוח אלהים מרחפת על פני המים ויאמר אלהים יהי אור ויהי אור";
        assert!(!is_unreadable_text(hebrew));
        assert!(is_unreadable_text(
            &hebrew.chars().rev().collect::<String>()
        ));
    }

    #[test]
    fn a_word_begins_with_a_letter() {
        // Bengali, whose `ি` is drawn before its letter, in a font that names other letters than it
        // draws, and Gujarati and Tamil in one that gives some of them codes of no character: three
        // files in open access read so.
        for page in [
            "িাাংলার িমাগি একটি নতুন িাাংস্কৃবতক ও ধ্মীয় পবরগিে বতবর হগয়বিল এই পবরবিবতগত মানুগষর মগধ্য \
             িহি ও মানবিক ধ্মীয় পগের প্রবত আগ্রহ িৃবে পায় এই িামাবিক ও ধ্মীয় পটভূবমই ভবক্ত",
            "\u{AA9}ાયીલલ્ક્મને \u{AA9}\u{ACA}તાનું અને ધ્રુલદેલીનું રગ્ન કયાલી દેલા મલનંતી કયે છે \
             \u{AA9}ાયીલલ્ક્મ આ પ્રેભરગ્નને લધાલે છે ચંદ્રગુપ્ત ઘેયામેરા યાજભશે રને ખ\u{ACA}રી નાખે છે",
            "\u{BA1}\u{BA5}ிழ்ம\u{BA5}ொ\u{BAB}ி \u{BA5}ற்றும் இனக்கி\u{BA6}ப் தன்ணொட்டு ஆய்\u{BAC}ி\u{BA1}ழ் \
             அநிஞர்கபொல் \u{BA5}\u{BA1}ிப்தேடு மெய்\u{BA6}ப்தடும் அர\u{BA7}\u{BA6}ொண்டு",
        ] {
            assert!(is_unreadable_text(page), "{page}");
        }
        // The full stop of Hindi, typed as a code that Gujarati leaves free.
        let typed = "ગુજરાત ભારતના પશ્ચિમ કિનારે આવેલું એક રાજ્ય છે અને તેની રાજધાની ગાંધીનગર છે જ્યારે \
                     અમદાવાદ સૌથી મોટું શહેર છે\u{AE4} ";
        assert!(!is_unreadable_text(&typed.repeat(4)));
    }

    #[test]
    fn a_page_that_reads_well_may_hold_them_elsewhere() {
        // A space forgotten, which the eye does not see, and the prayer for the Prophet, whose one
        // character a font may name by its words.
        let typed = ARABIC.replace("المدرسة الابتدائية", "المدرسةالابتدائية");
        assert!(!is_unreadable_text(&typed));
        let prayer = "قال رسول الله صلىاللهعليهوسلم في الحديث الذي رواه البخاري ومسلم. ";
        assert!(!is_unreadable_text(&prayer.repeat(12)));
        // The long vowel of the Quran's spelling, inside its words.
        let quran = "وَأَنزَلَ ٱلتَّوْرَىٰةَ وَٱلْإِنجِيلَ مِن قَبْلُ هُدًى لِّلنَّاسِ هَدَىٰهُمْ وَهَدَىٰكُمْ \
                     وَهَدَىٰنَا وَءَاتَىٰهُمْ وَءَاتَىٰكُمْ تَقْوَىٰهُمْ مَوْلَىٰكُمْ مَوْلَىٰنَا";
        assert!(!is_unreadable_text(quran));
        // Uyghur, where `ى` is a vowel like another.
        let uyghur = "ھەممە ئادەم زاتىدىنلا ئەركىن، ئىززەت-ھۆرمەت ۋە ھوقۇقتا باپباراۋەر بولۇپ \
                      تۇغۇلغان. ئۇلار ئەقىلگە ۋە ۋىجدانغا ئىگە ھەمدە بىر-بىرىگە قېرىنداشلىق \
                      مۇناسىۋىتىگە خاس روھ بىلەن مۇئامىلە قىلىشى كېرەك.";
        assert!(!is_unreadable_text(uyghur));
        // A French page that quotes a few words from such a font.
        let french = "Le bulletin de l'association paraît chaque mois à Dakar depuis 1957 et \
                      rend compte des écoles, des conférences et des livres que ses membres \
                      publient en français et en arabe";
        assert!(!is_unreadable_text(&format!(
            "{french} (علىم، نصىص، صىرة، جمهىرية)."
        )));
    }

    #[test]
    fn words_run_together_are_no_words() {
        let page = "AGRICULTURAL STUDENTS RETURN TO THE FARM. A recent inquiry by Dean Burnett of \
                    the agricultural college into the occupation its students intend to follow \
                    reached 171 of them. Many of the women who study there are still in doubt.";
        assert!(!is_unreadable_text(page));
        assert!(is_unreadable_text(&page.replace(' ', "")));
        // One address or a long word on the page is not the page.
        let long = "Rindfleischetikettierungsüberwachungsaufgabenübertragungsgesetz";
        assert!(!is_unreadable_text(&format!("{page} {long}")));
        // Languages that put no space between their words.
        for unspaced in [
            "人人生而自由在尊严和权利上一律平等他们赋有理性和良心并应以兄弟关系的精神相对待",
            "すべての人間は生まれながらにして自由でありかつ尊厳と権利とについて平等である",
            "มนุษย์ทั้งหลายเกิดมามีอิสระและเสมอภาคกันในเกียรติศักดิ์และสิทธิต่างมีเหตุผลและมโนธรรม",
        ] {
            assert!(!is_unreadable_text(&[unspaced; 4].join(" ")), "{unspaced}");
        }
    }
}
