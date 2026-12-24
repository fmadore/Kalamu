#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

const SERVER: &str = "(a server's address)";

fn plain(line: &str) -> String {
    Scrubber::default().line(line)
}

#[test]
fn a_windows_home_path_keeps_its_last_two_parts() {
    assert_eq!(
        plain(r"open failed path=C:\Users\Jean Dupont\Documents\Fonds\lettre.pdf error=denied"),
        r"open failed path=…\Fonds\lettre.pdf error=denied"
    );
}

#[test]
fn the_user_folder_is_named_user_when_it_is_among_the_last_parts() {
    assert_eq!(
        plain(r"in C:\Users\jdupont\notes.txt"),
        r"in …\(user)\notes.txt"
    );
    assert_eq!(plain("in /Users/jdupont"), "in …/Users/(user)");
    assert_eq!(plain("in /home/jdupont/a"), "in …/(user)/a");
}

#[test]
fn a_path_in_a_values_debug_form_is_shortened() {
    assert_eq!(
        plain(r#"path="C:\\Users\\jdupont\\AppData\\Local\\Kalamu Data\\kalamu.sqlite""#),
        r#"path="…\Kalamu Data\kalamu.sqlite""#
    );
}

#[test]
fn a_mac_path_ends_where_the_message_goes_on() {
    assert_eq!(
        plain("could not read /Users/jdupont/Desktop/Entretien 3.m4a: permission denied"),
        "could not read …/Desktop/Entretien 3.m4a: permission denied"
    );
}

#[test]
fn an_apostrophe_is_part_of_a_folders_name() {
    assert_eq!(
        plain(
            r"open failed path=C:\Users\N'Diaye\L'enquête de Kita\Entretien d'Awa.txt error=denied"
        ),
        r"open failed path=…\L'enquête de Kita\Entretien d'Awa.txt error=denied"
    );
    assert_eq!(plain("in /Users/N'Diaye"), "in …/Users/(user)");
    // Between apostrophes, a path ends at the one no letter follows.
    assert_eq!(
        plain("cannot open '/home/N'Diaye/Fonds/L'enquête.txt' for reading"),
        "cannot open '…/Fonds/L'enquête.txt' for reading"
    );
}

#[test]
fn a_share_is_shortened() {
    assert_eq!(
        plain(r"copied to \\labo-serveur\archives\2024\scan.tif"),
        r"copied to …\2024\scan.tif"
    );
}

#[test]
fn what_is_no_path_is_left() {
    for line in [
        "kalamu=info,kalamu_engine=info,warn",
        "3 of 12 pages read in 1/2 the time",
        "job=7c1d2a52-3f2b-4c1e-9a3b-0d4e5f6a7b8c finished",
        "src/engine.rs:12:5",
    ] {
        assert_eq!(plain(line), line);
    }
}

#[test]
fn an_address_keeps_its_host_and_path_but_not_its_query() {
    assert_eq!(
        plain(
            "POST https://generativelanguage.googleapis.com/v1beta/models/gemini:generateContent?key=AIzaSyA1b2C3d4E5f6G7h8I9j0KlMnOpQrStUv failed"
        ),
        "POST https://generativelanguage.googleapis.com/v1beta/models/gemini:generateContent?… failed"
    );
    assert_eq!(
        plain("url (https://user:pass@api.openai.com/v1/files)"),
        "url (https://api.openai.com/v1/files)"
    );
}

#[test]
fn a_local_or_own_server_loses_its_address() {
    assert_eq!(plain("http://localhost:11434/api/tags"), SERVER);
    assert_eq!(
        plain("sent to http://192.168.1.20:8080/v1."),
        format!("sent to {SERVER}.")
    );
    assert_eq!(plain("http://gpu-box:8000/v1"), SERVER);
    let own = Scrubber::new(["https://llm.my-lab.example.org".to_owned()]);
    assert_eq!(own.line("https://llm.my-lab.example.org/v1/chat"), SERVER);
}

#[test]
fn keys_are_taken_out_by_label_and_by_shape() {
    assert_eq!(
        plain("Authorization: Bearer abc.def.ghi"),
        "Authorization: Bearer (a key)"
    );
    assert_eq!(plain("x-api-key: 0123456789"), "x-api-key: (a key)");
    assert_eq!(
        plain("api_key=\"hunter2\" next"),
        "api_key=\"(a key)\" next"
    );
    assert_eq!(
        plain("refused sk-ant-api03-AbCdEf0123456789xyz"),
        "refused (a key)"
    );
    assert_eq!(
        plain("a Mistral key q8ZbT4nR7wXy2KpL9mVc3HsD6fJa1GeU"),
        "a Mistral key (a key)"
    );
    assert_eq!(plain("AIzaSyA1b2C3d4E5f6G7h8I9j0KlMnOpQrStUv"), KEY);
}

#[test]
fn ids_and_hashes_are_kept() {
    for line in [
        "batch=msgbatch_01HkcTjaV5uDC8jWR4ZsDV8d collected",
        // A provider's id for a failed request, as its error ends: kept for a report to it.
        "error=Overloaded (request id req_011CSHoEeqs5C35K2UUqR7Fy)",
        "error=Service unavailable (request id 0199a1b2c3d47e8f9a0b1c2d3e4f5a6b)",
        "sha256=9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
        "basic latin only",
        "monkey=12",
    ] {
        assert_eq!(plain(line), line);
    }
}

#[test]
fn a_title_and_a_repeated_stretch_an_earlier_version_logged_are_left_out() {
    assert_eq!(
        plain("skipping media part document=Entretien Moussa Ouédraogo part=2 error=no sound"),
        "skipping media part document=(text left out) part=2 error=no sound"
    );
    assert_eq!(
        plain("an answer that repeats itself was stopped stretch=il est mort à Kita repeats=40"),
        "an answer that repeats itself was stopped stretch=(text left out) repeats=40"
    );
    // The document's identifier, logged instead of its title, is kept.
    let line = "part left out document=0194c1f0-8a3e-7cc2-9f7e-2b1f6d4e5a60 part=2";
    assert_eq!(plain(line), line);
}

#[test]
fn a_text_field_loses_its_value() {
    assert_eq!(
        plain("WARN answer not read text=Le Gouverneur ordonne que les chefs job=12"),
        "WARN answer not read text=(text left out) job=12"
    );
    assert_eq!(
        plain(r#"prompt="Lis cette page" model=x"#),
        "prompt=(text left out) model=x"
    );
}

#[test]
fn a_long_quoted_passage_loses_its_words_and_a_short_value_stays() {
    assert_eq!(
        plain(r#"error=expected value, got "Le Gouverneur de la colonie a ordonné que""#),
        r#"error=expected value, got "(text left out)""#
    );
    assert_eq!(
        plain(r#"thread "tokio-runtime-worker""#),
        r#"thread "tokio-runtime-worker""#
    );
    assert_eq!(
        plain("« un passage assez long pour être une phrase »"),
        "«(text left out)»"
    );
}

#[test]
fn private_words_go_wherever_they_are_left() {
    let scrubber = Scrubber::new([
        "Jean Dupont".to_owned(),
        "Lab GPU".to_owned(),
        "x".to_owned(),
    ]);
    assert_eq!(
        scrubber.line("server lab gpu refused; signed in as JEAN DUPONT"),
        "server (private) refused; signed in as (private)"
    );
}

#[test]
fn a_line_is_cut() {
    let long = "a".repeat(LINE_MAX + 50);
    let line = plain(&long);
    assert_eq!(line.chars().count(), LINE_MAX);
    assert!(line.ends_with('…'));
}

#[test]
fn json_strings_are_cut_down_and_keys_kept() {
    let value = serde_json::json!({
        "home": "C:\\Users\\jdupont\\Kalamu Data",
        "count": 3,
        "list": ["sk-proj-0123456789abcdefghij"],
    });
    let shown = Scrubber::default().json(value);
    assert_eq!(shown["home"], "…\\(user)\\Kalamu Data");
    assert_eq!(shown["count"], 3);
    assert_eq!(shown["list"][0], KEY);
}
