//! The words a date is written with, in the languages of Kalamu's sources: small letters, without
//! accents or vowel marks, as [`super::tokens`] gives them.

/// Months as English, French, German and Arabic name and shorten them, without accents.
pub(super) const MONTHS: [&[&str]; 12] = [
    &[
        "january",
        "jan",
        "janvier",
        "janv",
        "januar",
        "jaenner",
        "janner",
        "يناير",
        "جانفي",
    ],
    &[
        "february",
        "feb",
        "fevrier",
        "fevr",
        "fev",
        "februar",
        "فبراير",
        "فيفري",
    ],
    &["march", "mar", "mars", "marz", "maerz", "mrz", "مارس"],
    &["april", "apr", "avril", "avr", "ابريل", "افريل"],
    &["may", "mai", "مايو", "ماي"],
    &["june", "jun", "juin", "juni", "يونيو", "جوان"],
    &["july", "jul", "juillet", "juil", "juli", "يوليو", "جويلية"],
    &["august", "aug", "aout", "اغسطس", "اوت"],
    &["september", "sept", "sep", "septembre", "سبتمبر"],
    &["october", "oct", "octobre", "oktober", "okt", "اكتوبر"],
    &["november", "nov", "novembre", "نوفمبر"],
    &["december", "dec", "decembre", "dezember", "dez", "ديسمبر"],
];

/// Months of the Hijri calendar, as the sources Kalamu reads spell them: the year that follows
/// one is not a Gregorian year.
pub(super) const HIJRI_MONTHS: &[&str] = &[
    "muharram",
    "moharram",
    "safar",
    "rabi",
    "rabia",
    "jumada",
    "joumada",
    "djoumada",
    "rajab",
    "redjeb",
    "shaban",
    "chaabane",
    "chaban",
    "ramadan",
    "ramadhan",
    "shawwal",
    "chaoual",
    "chawwal",
    "dhu",
    "dhou",
    "dhul",
    "محرم",
    "صفر",
    "ربيع",
    "جمادى",
    "جمادي",
    "رجب",
    "شعبان",
    "رمضان",
    "شوال",
    "ذو",
    "ذي",
];
/// Written after a year of the Hijri calendar.
pub(super) const HIJRI: &[&str] = &[
    "h",
    "ah",
    "hijri",
    "hegire",
    "hegira",
    "ه",
    "هج",
    "هجري",
    "هجرية",
];

pub(super) const NO_DATE: &[&str] = &[
    "sd",
    "nd",
    "undated",
    "sans date",
    "no date",
    "non date",
    "non datee",
    "ohne datum",
    "od",
    "unknown",
    "inconnue",
    "inconnu",
    "date inconnue",
    "unbekannt",
    "undatiert",
    "بدون تاريخ",
];
pub(super) const ABOUT: &[&str] = &[
    "c",
    "ca",
    "circa",
    "about",
    "around",
    "approximately",
    "probably",
    "possibly",
    "vers",
    "environ",
    "probablement",
    "peut",
    "um",
    "etwa",
    "gegen",
    "wohl",
    "vermutlich",
    "حوالي",
    "نحو",
];
/// Before or after a date: the date itself is not known.
pub(super) const OPEN: &[&str] = &[
    "before", "after", "avant", "apres", "vor", "nach", "since", "depuis", "seit", "قبل", "بعد",
    "ante", "post",
];
pub(super) const BETWEEN: &[&str] = &["between", "entre", "zwischen", "بين"];
pub(super) const AND: &[&str] = &["and", "et", "und", "و"];
pub(super) const TO: &[&str] = &[
    "to", "until", "till", "through", "a", "au", "jusqu", "bis", "الى", "حتى",
];
pub(super) const CENTURY: &[&str] = &[
    "century",
    "centuries",
    "siecle",
    "siecles",
    "jahrhundert",
    "jahrhunderts",
    "jahrhunderte",
    "jh",
    "jhd",
    "القرن",
];
/// Stands before a number that is no year.
pub(super) const NUMBERED: &[&str] = &[
    "no", "nr", "n", "num", "numero", "number", "p", "pp", "vol", "fol",
];
/// Passed over between a day, a month and a year.
pub(super) const LINKS: &[&str] = &["of", "de", "du", "the", "den", "le"];
pub(super) const ORDINALS: &[&str] = &["st", "nd", "rd", "th", "er", "e", "eme", "re"];
