use super::*;

/// A reading written short: the first day, the last, the kind, and `?` when uncertain.
fn said(text: &str) -> String {
    match read_date(text) {
        ReadDate::Undated => "undated".into(),
        ReadDate::Unread => "unread".into(),
        ReadDate::Read(d) => {
            let day = |d: Day| format!("{}-{:02}-{:02}", d.year, d.month, d.day);
            let sure = if d.uncertain { "?" } else { "" };
            match d.kind {
                DateKind::Day => format!("{}{sure}", day(d.from)),
                DateKind::Month => format!("{}-{:02}{sure}", d.from.year, d.from.month),
                DateKind::Year => format!("{}{sure}", d.from.year),
                DateKind::Range => format!("{} to {}{sure}", day(d.from), day(d.to)),
            }
        }
    }
}

fn all(cases: &[(&str, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .map(|(text, expected)| (text, expected, said(text)))
        .filter(|(_, expected, read)| read != *expected)
        .map(|(text, expected, read)| format!("{text}: {read}, not {expected}"))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn dates_known_to_the_day_the_month_or_the_year() {
    all(&[
        ("1957-03-05", "1957-03-05"),
        ("2024-03-14T10:30:00Z", "2024-03-14"),
        ("5 mars 1957", "1957-03-05"),
        ("1er août 1957", "1957-08-01"),
        ("1ᵉʳ août 1957", "1957-08-01"),
        ("March 5, 1957", "1957-03-05"),
        ("5th of March 1957", "1957-03-05"),
        ("Tuesday 5 March 1957", "1957-03-05"),
        ("5. März 1957", "1957-03-05"),
        ("05.03.1957", "1957-03-05"),
        ("25/03/1957", "1957-03-25"),
        ("03/25/1957", "1957-03-25"),
        ("٥ مارس ١٩٥٧", "1957-03-05"),
        ("1957-05", "1957-05"),
        ("mai 1957", "1957-05"),
        ("Dec. 1957", "1957-12"),
        ("1957", "1957"),
        ("Le Devoir, 1957", "1957"),
        ("spring 1957", "1957"),
    ]);
}

#[test]
fn ranges_decades_and_centuries() {
    all(&[
        ("1891-1893", "1891-01-01 to 1893-12-31"),
        ("1891–93", "1891-01-01 to 1893-12-31"),
        ("de 1891 à 1893", "1891-01-01 to 1893-12-31"),
        ("from 1891 to 1893", "1891-01-01 to 1893-12-31"),
        ("5-7 mars 1957", "1957-03-05 to 1957-03-07"),
        ("March 5–7, 1957", "1957-03-05 to 1957-03-07"),
        ("5 et 6 mars 1957", "1957-03-05 to 1957-03-06"),
        ("janvier-mars 1957", "1957-01-01 to 1957-03-31"),
        ("28 février au 3 mars 1957", "1957-02-28 to 1957-03-03"),
        // An ending or a full stop before the dash.
        ("du 1er au 5 mars 1957", "1957-03-01 to 1957-03-05"),
        ("5th–7th March 1957", "1957-03-05 to 1957-03-07"),
        ("March 5th–7th, 1957", "1957-03-05 to 1957-03-07"),
        ("1.–5. März 1957", "1957-03-01 to 1957-03-05"),
        ("5 janv. - 7 févr. 1957", "1957-01-05 to 1957-02-07"),
        ("janv.-mars 1957", "1957-01-01 to 1957-03-31"),
        ("mai 1957 - juin 1958", "1957-05-01 to 1958-06-30"),
        ("1890s", "1890-01-01 to 1899-12-31"),
        ("années 1890", "1890-01-01 to 1899-12-31"),
        ("XIXe siècle", "1801-01-01 to 1900-12-31"),
        ("19th century", "1801-01-01 to 1900-12-31"),
        ("19. Jahrhundert", "1801-01-01 to 1900-12-31"),
    ]);
}

#[test]
fn a_range_from_before_1500_is_a_range() {
    all(&[
        ("1300-1900", "1300-01-01 to 1900-12-31"),
        ("de 1250 à 1850", "1250-01-01 to 1850-12-31"),
        ("1344-1950", "1344-01-01 to 1950-12-31"),
        ("14th century–19th century", "1301-01-01 to 1900-12-31"),
        ("XIVe siècle – XIXe siècle", "1301-01-01 to 1900-12-31"),
        ("XVe siècle au XXe siècle", "1401-01-01 to 2000-12-31"),
        ("XIIIe siècle - XIXe siècle", "1201-01-01 to 1900-12-31"),
    ]);
}

/// The word for a century is most often said once, after the last of them.
#[test]
fn centuries_named_by_one_word_are_all_read() {
    let two = "1701-01-01 to 1900-12-31";
    all(&[
        ("18th–19th century", two),
        ("18th-19th centuries", two),
        ("18th/19th century", two),
        ("from the 18th to the 19th century", two),
        ("18th and 19th centuries", two),
        ("late 18th–early 19th century", two),
        ("mid-18th to mid-19th century", two),
        ("18-19th century", two),
        ("XVIIIe-XIXe siècle", two),
        ("XVIIIᵉ–XIXᵉ siècles", two),
        ("XVIII-XIXe siècle", two),
        ("du XVIIIe au XIXe siècle", two),
        ("XVIIIe et XIXe siècles", two),
        ("XVIIIe siècle et XIXe siècle", two),
        ("XVIIIe, XIXe siècle", two),
        ("fin XVIIIe - début XIXe siècle", two),
        ("fin du XVIIIe siècle - début du XIXe siècle", two),
        (
            "début XVIIIe - fin XVIIIe siècle",
            "1701-01-01 to 1800-12-31",
        ),
        ("18e-19e siècle", two),
        ("18./19. Jahrhundert", two),
        ("Ende 18. bis Anfang 19. Jh.", two),
        (
            "entre le XVIIIe et le XIXe siècle",
            "1701-01-01 to 1900-12-31?",
        ),
        ("14th–19th century", "1301-01-01 to 1900-12-31"),
        ("XIIIe-XIXe siècle", "1201-01-01 to 1900-12-31"),
        ("IXe-XIe siècle", "801-01-01 to 1100-12-31"),
        ("16th, 17th and 18th centuries", "1501-01-01 to 1800-12-31"),
        ("2e moitié du XIXe siècle", "1801-01-01 to 1900-12-31"),
        ("fin 1957", "1957"),
        ("5 mars à fin 1957", "1957"),
        // Never half of what is written.
        ("XVIe et XIXe siècles", "unread"),
        ("XIIIe siècle et XIXe siècle", "unread"),
        ("18th or 19th century", "unread"),
        ("2e moitié du XVIIIe - 1re moitié du XIXe siècle", "unread"),
        ("XVIIIe siècle - XIXe", "unread"),
        ("19th–18th century", "unread"),
        ("9th century", "unread"),
        // A number and a century, days.
        ("Carton 17, 18e siècle", "1701-01-01 to 1800-12-31"),
        ("Louis XVI au XIXe siècle", "1801-01-01 to 1900-12-31"),
        ("18-19 mars 1957", "1957-03-18 to 1957-03-19"),
    ]);
}

#[test]
fn what_the_source_is_not_sure_of_is_said() {
    all(&[
        ("[1912]", "1912?"),
        ("1912?", "1912?"),
        ("c. 1912", "1912?"),
        ("ca. mars 1912", "1912-03?"),
        ("vers 1912", "1912?"),
        ("entre 1912 et 1915", "1912-01-01 to 1915-12-31?"),
        ("1910/12", "1910-01-01 to 1912-12-31?"),
    ]);
}

#[test]
fn nothing_is_guessed() {
    all(&[
        ("", "undated"),
        ("s.d.", "undated"),
        ("n. d.", "undated"),
        ("sans date", "undated"),
        ("Undated", "undated"),
        // Day and month could be either.
        ("05/03/1957", "1957"),
        ("le 12 du courant", "unread"),
        ("5 mars", "unread"),
        ("5/3/57", "unread"),
        ("avant 1912", "unread"),
        ("after 1912", "unread"),
        ("31 février 1957", "unread"),
        ("1915-1912", "unread"),
        ("1912, réimprimé en 1956", "unread"),
        ("no. 1912", "unread"),
        ("une lettre", "unread"),
    ]);
}

#[test]
fn a_hijri_year_is_not_taken_for_a_gregorian_one() {
    all(&[
        ("15 Ramadan 1344", "unread"),
        ("1344 H", "unread"),
        ("1344 de l'hégire", "unread"),
        ("١٥ رمضان ١٣٤٤ هـ", "unread"),
        ("1344/1926", "1926"),
        ("1344 (1926)", "1926"),
        ("15 Ramadan 1344 (29 mars 1926)", "1926-03-29"),
        // The year of each calendar is told by converting one: 1344 began in July 1925.
        ("1344-1926", "1926"),
        ("1926 (1344)", "1926"),
        ("1344/29 mars 1926", "1926-03-29"),
        ("1344/1925-26", "1925-01-01 to 1926-12-31"),
        ("1200/1786", "1786"),
        ("1300/1883", "1883"),
        ("1445/2024", "2024"),
        ("1344 (1900)", "unread"),
        // A century of each, the sixth after the other.
        ("13th/19th century", "1801-01-01 to 1900-12-31"),
        ("XIVe/XXe siècle", "1901-01-01 to 2000-12-31"),
        ("13th century/19th century", "1801-01-01 to 1900-12-31"),
        (
            "11th/17th to 13th/19th centuries",
            "1601-01-01 to 1900-12-31",
        ),
        ("12th–13th/18th–19th centuries", "unread"),
    ]);
}

#[test]
fn a_date_falls_in_one_bar_or_runs_over_several() {
    let bar = |text: &str, step| match read_date(text) {
        ReadDate::Read(d) => d.bar(step),
        _ => None,
    };
    assert_eq!(bar("1891-1893", TimeStep::Year), None);
    assert_eq!(bar("1891-1893", TimeStep::Decade), Some(1890));
    assert_eq!(bar("1957-05", TimeStep::Year), Some(1957));
    assert_eq!(bar("XIXe siècle", TimeStep::Decade), None);
}

#[test]
fn impossible_iso_day_or_month_dates_are_unread() {
    for bad in [
        "1957-05-99",
        "1957-05-32",
        "1957-05-00",
        "1957-13-05",
        "1957-00-05",
        "1957-02-30",
    ] {
        assert_eq!(read_date(bad), ReadDate::Unread, "{bad}");
    }
    assert!(matches!(
        read_date("1957-05"),
        ReadDate::Read(d) if d.kind == DateKind::Month
    ));
    assert!(matches!(
        read_date("1957-05-1957-08"),
        ReadDate::Read(d) if d.kind == DateKind::Range
    ));
}
