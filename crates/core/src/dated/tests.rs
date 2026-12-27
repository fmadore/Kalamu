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
    for (text, expected) in cases {
        assert_eq!(&said(text), expected, "{text}");
    }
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
        ("mai 1957 - juin 1958", "1957-05-01 to 1958-06-30"),
        ("1890s", "1890-01-01 to 1899-12-31"),
        ("années 1890", "1890-01-01 to 1899-12-31"),
        ("XIXe siècle", "1801-01-01 to 1900-12-31"),
        ("19th century", "1801-01-01 to 1900-12-31"),
        ("19. Jahrhundert", "1801-01-01 to 1900-12-31"),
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
