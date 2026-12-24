//! The language a transcription server says it heard. OpenAI's own `whisper-1` and `whisper.cpp`'s
//! server answer with Whisper's English name for it (`french`), others with its code (`fr`):
//! Kalamu keeps the code, which the exports write and the language lists are read by.

use kalamu_core::LanguageCode;

/// Whisper's languages by their English names, its other names for some included.
#[rustfmt::skip]
const NAMES: [(&str, &str); 112] = [
    ("afrikaans", "af"),
    ("albanian", "sq"),
    ("amharic", "am"),
    ("arabic", "ar"),
    ("armenian", "hy"),
    ("assamese", "as"),
    ("azerbaijani", "az"),
    ("bashkir", "ba"),
    ("basque", "eu"),
    ("belarusian", "be"),
    ("bengali", "bn"),
    ("bosnian", "bs"),
    ("breton", "br"),
    ("bulgarian", "bg"),
    ("burmese", "my"),
    ("cantonese", "yue"),
    ("castilian", "es"),
    ("catalan", "ca"),
    ("chinese", "zh"),
    ("croatian", "hr"),
    ("czech", "cs"),
    ("danish", "da"),
    ("dutch", "nl"),
    ("english", "en"),
    ("estonian", "et"),
    ("faroese", "fo"),
    ("finnish", "fi"),
    ("flemish", "nl"),
    ("french", "fr"),
    ("galician", "gl"),
    ("georgian", "ka"),
    ("german", "de"),
    ("greek", "el"),
    ("gujarati", "gu"),
    ("haitian", "ht"),
    ("haitian creole", "ht"),
    ("hausa", "ha"),
    ("hawaiian", "haw"),
    ("hebrew", "he"),
    ("hindi", "hi"),
    ("hungarian", "hu"),
    ("icelandic", "is"),
    ("indonesian", "id"),
    ("italian", "it"),
    ("japanese", "ja"),
    ("javanese", "jv"),
    ("kannada", "kn"),
    ("kazakh", "kk"),
    ("khmer", "km"),
    ("korean", "ko"),
    ("lao", "lo"),
    ("latin", "la"),
    ("latvian", "lv"),
    ("letzeburgesch", "lb"),
    ("lingala", "ln"),
    ("lithuanian", "lt"),
    ("luxembourgish", "lb"),
    ("macedonian", "mk"),
    ("malagasy", "mg"),
    ("malay", "ms"),
    ("malayalam", "ml"),
    ("maltese", "mt"),
    ("mandarin", "zh"),
    ("maori", "mi"),
    ("marathi", "mr"),
    ("moldavian", "ro"),
    ("moldovan", "ro"),
    ("mongolian", "mn"),
    ("myanmar", "my"),
    ("nepali", "ne"),
    ("norwegian", "no"),
    ("nynorsk", "nn"),
    ("occitan", "oc"),
    ("panjabi", "pa"),
    ("pashto", "ps"),
    ("persian", "fa"),
    ("polish", "pl"),
    ("portuguese", "pt"),
    ("punjabi", "pa"),
    ("pushto", "ps"),
    ("romanian", "ro"),
    ("russian", "ru"),
    ("sanskrit", "sa"),
    ("serbian", "sr"),
    ("shona", "sn"),
    ("sindhi", "sd"),
    ("sinhala", "si"),
    ("sinhalese", "si"),
    ("slovak", "sk"),
    ("slovenian", "sl"),
    ("somali", "so"),
    ("spanish", "es"),
    ("sundanese", "su"),
    ("swahili", "sw"),
    ("swedish", "sv"),
    ("tagalog", "tl"),
    ("tajik", "tg"),
    ("tamil", "ta"),
    ("tatar", "tt"),
    ("telugu", "te"),
    ("thai", "th"),
    ("tibetan", "bo"),
    ("turkish", "tr"),
    ("turkmen", "tk"),
    ("ukrainian", "uk"),
    ("urdu", "ur"),
    ("uzbek", "uz"),
    ("valencian", "ca"),
    ("vietnamese", "vi"),
    ("welsh", "cy"),
    ("yiddish", "yi"),
    ("yoruba", "yo"),
];

/// The code of the language a server names; `None` for what is neither a name of Whisper's nor
/// written as a code (`auto`, `unknown`, nothing).
pub(super) fn language(said: &str) -> Option<LanguageCode> {
    let said = said.trim();
    let name = said.to_ascii_lowercase();
    if let Some((_, code)) = NAMES.iter().find(|(known, _)| *known == name) {
        return Some(LanguageCode::new(*code));
    }
    let primary = said.split(['-', '_']).next().unwrap_or_default();
    let is_code = (2..=3).contains(&primary.len())
        && said
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        && primary.chars().all(|c| c.is_ascii_alphabetic())
        && !primary.eq_ignore_ascii_case("und");
    is_code.then(|| LanguageCode::new(said))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_whisper_s_is_kept_as_its_code() {
        let heard = |said: &str| language(said).map(|code| code.as_str().to_string());
        for (said, code) in [
            ("french", "fr"),
            (" English ", "en"),
            ("haitian creole", "ht"),
            // Lao's name is written as a code of another list.
            ("lao", "lo"),
            ("fr", "fr"),
            ("yue", "yue"),
            ("pt-BR", "pt-br"),
        ] {
            assert_eq!(heard(said).as_deref(), Some(code), "{said}");
        }
        for said in ["", "auto", "unknown", "und", "12", "f", "français"] {
            assert_eq!(heard(said), None, "{said}");
        }
    }
}
