#![allow(clippy::unwrap_used)]

use super::*;

/// The one table of `text`, which holds nothing else.
fn table(text: &str) -> Table {
    match stretches(text).as_slice() {
        [Stretch::Table(table)] => table.clone(),
        other => panic!("not one table: {other:?}"),
    }
}

/// `text` as the text file writes it.
fn lines(text: &str) -> String {
    in_lines(text, "\t")
}

const SCHOOLS: &str = "<table><caption>Écoles ouvertes</caption>\
    <tr><th rowspan=\"2\">Cercle</th><th colspan=\"2\">Écoles</th></tr>\
    <tr><th>1956</th><th>1957</th></tr>\
    <tr><td>Kayes</td><td>12</td><td>14</td></tr></table>";

#[test]
fn each_cell_has_its_place() {
    let table = table(SCHOOLS);
    assert_eq!(
        (table.caption.as_str(), table.width),
        ("Écoles ouvertes", 3)
    );
    let cells: Vec<_> = table
        .rows
        .iter()
        .flatten()
        .map(|c| (c.words.as_str(), c.heading, c.column, c.columns, c.rows))
        .collect();
    assert_eq!(
        cells,
        [
            ("Cercle", true, 0, 1, 2),
            ("Écoles", true, 1, 2, 1),
            ("1956", true, 1, 1, 1),
            ("1957", true, 2, 1, 1),
            ("Kayes", false, 0, 1, 1),
            ("12", false, 1, 1, 1),
            ("14", false, 2, 1, 1),
        ]
    );
    let second = &table.across()[1];
    assert!(matches!(second[0], Place::Covered(cell) if cell.words == "Cercle"));
    assert!(matches!(second[2], Place::Starts(cell) if cell.words == "1957"));
}

#[test]
fn a_table_as_lines_stands_apart_from_the_words_around_it() {
    let set = "Écoles ouvertes\nCercle\tÉcoles\t\n\t1956\t1957\nKayes\t12\t14";
    assert_eq!(lines(SCHOOLS), set);
    assert_eq!(
        in_lines(SCHOOLS, " | ").lines().last(),
        Some("Kayes | 12 | 14")
    );
    for (before, after) in [("Rapport :\n\n", "\n\nBamako"), ("", ""), ("\n", "\n")] {
        let text = format!("{before}{SCHOOLS}{after}");
        assert_eq!(lines(&text), format!("{before}{set}{after}"));
    }
    let close = format!("Rapport :{SCHOOLS}Bamako{SCHOOLS}{SCHOOLS}");
    assert_eq!(
        lines(&close),
        format!("Rapport :\n{set}\nBamako\n{set}\n\n{set}")
    );
}

#[test]
fn a_text_without_a_table_is_left_as_it_is() {
    for text in [
        "",
        "Bamako, le 12 juin 1958.\n\n**Rapport** <i>annuel</i>",
        "a < b, <td>12</td>, <table 12",
        "| Cercle | 1956 |\n|---|---|\n| Kayes | 12 |",
    ] {
        assert_eq!(stretches(text), [Stretch::Words(text)]);
        assert_eq!(lines(text), text);
    }
}

#[test]
fn the_marks_a_model_leaves_out_are_understood() {
    let open = "<TABLE border=1><thead><tr><th>Cercle<th>1956<tbody><tr><td>Kayes<td>12\n\
                <tr><td>Ségou</TABLE>";
    assert_eq!(lines(open), "Cercle\t1956\nKayes\t12\nSégou\t");
    // A row's cells without the row's own mark, and a heading's row without `<th>`.
    let bare = "<table><thead><tr><td>Cercle</td></tr></thead><td>Kayes</td></table>";
    let table = table(bare);
    let headings: Vec<_> = table.rows.iter().map(|row| row[0].heading).collect();
    assert_eq!(headings, [true, false]);
}

#[test]
fn a_cell_s_words_are_what_a_reader_sees() {
    let cell = |words: &str| {
        let table = table(&format!("<table><tr><td>{words}</td></tr></table>"));
        table.rows[0][0].words.clone()
    };
    assert_eq!(cell(" Dupont \n &amp;  <b>fils</b> "), "Dupont\n& fils");
    assert_eq!(cell("Kayes<br/>Ségou<p>Mopti</p>"), "Kayes\nSégou\nMopti");
    assert_eq!(cell("&nbsp;"), "");
    assert_eq!(cell("12\u{a0}500 F"), "12\u{a0}500 F");
    // Outside a table these are left as written too.
    assert_eq!(
        cell("XIX<sup>e</sup> **siècle**"),
        "XIX<sup>e</sup> **siècle**"
    );
    assert_eq!(cell("a &lt;br&gt; b"), "a <br> b");
}

#[test]
fn what_is_not_surely_a_table_is_left_as_written() {
    let wide = format!("<table><tr>{}</tr></table>", "<td>1</td>".repeat(64));
    for text in [
        "<table><tr><td><table><tr><td>12</td></tr></table></td></tr></table>",
        "<table>Cercle<tr><td>Kayes</td></tr></table>",
        "<table><tr><td>Kayes</td></tr>Ségou</table>",
        "<table></table>",
        "<table><tr></tr></table>",
        "<table><!-- none --><tr><td>1</td></tr></table>",
        wide.as_str(),
    ] {
        assert_eq!(stretches(text), [Stretch::Words(text)]);
    }
    // The next one is a table all the same.
    let both = "<table>Cercle</table>\n<table><tr><td>Kayes</td><td>12</td></tr></table>";
    assert_eq!(lines(both), "<table>Cercle</table>\nKayes\t12");
}

#[test]
fn an_answer_cut_short_keeps_the_rows_it_finished() {
    let cut = "<table><tr><td>Kayes</td><td>12</td></tr><tr><td>Ségou</td><td>1";
    assert_eq!(lines(cut), "Kayes\t12\n<tr><td>Ségou</td><td>1");
    let none = "<table><tr><td>Kayes</td><td>1";
    assert_eq!(lines(none), none);
}

#[test]
fn cells_that_cover_several_rows_stop_where_the_table_does() {
    let to_the_end = "<table><tr><td rowspan=0>A</td><td>1</td></tr><tr><td>2</td></tr></table>";
    assert_eq!(lines(to_the_end), "A\t1\n\t2");
    let past_it = "<table><tr><td rowspan='9' colspan=\"0\">A</td><td>1</td></tr></table>";
    let table = table(past_it);
    assert_eq!((table.width, table.rows[0][0].rows), (2, 1));
    // Both cells cover the row under them, which holds none: the next stands under them.
    let empty = "<table><tr><td rowspan=2>A</td><td rowspan=2>1</td></tr><tr></tr>\
                 <tr><td>B</td><td>2</td></tr></table>";
    assert_eq!(lines(empty), "A\t1\nB\t2");
    // A cell never covers another one's place.
    let met = "<table><tr><td>A</td><td rowspan=2>1</td></tr><tr><td colspan=2>B</td></tr></table>";
    assert_eq!(lines(met), "A\t1\nB\t");
}

/// The review sets a table by the same reading (`src/lib/tables.ts`), which these texts hold to
/// this one.
#[test]
fn the_review_reads_the_same_tables() {
    let wide = format!("<table><tr>{}</tr></table>", "<td>1</td>".repeat(64));
    let texts = [
        SCHOOLS,
        "Rapport :\n\n<table>\n<tr>\n<td> Kayes </td>\n<td>12\n500</td>\n</tr>\n</table>\n\nBamako",
        "<table><tr><td>A</td></tr></table><table><tr><td>B</td></tr></table>",
        "<TABLE border=1><thead><tr><th>Cercle<th>1956<tbody><tr><td>Kayes<td>12\n<tr><td>Ségou</TABLE>",
        "<table><thead><tr><td>Cercle</td></tr></thead><td>Kayes</td></table>",
        "<table><tr><td> Dupont \n &amp;  <b>fils</b> </td><td>Kayes<br/>Ségou<p>Mopti</p></td></tr></table>",
        "<table><tr><td>&nbsp;</td><td>12\u{a0}500 F</td><td>a &lt;br&gt; &#233;&unknown; b</td></tr></table>",
        "<table><tr><td>XIX<sup>e</sup> **siècle**</td><td></td></tr></table>",
        "<table><tr><td>Kayes</td><td>12</td></tr><tr><td>Ségou</td><td>1",
        "<table><tr><td>Kayes</td><td>1",
        "<table><tr><td rowspan=0>A</td><td>1</td></tr><tr><td>2</td></tr></table>",
        "<table><tr><td rowspan='9' colspan=\"0\">A</td><td>1</td></tr></table>",
        "<table><tr><td rowspan=2>A</td><td rowspan=2>1</td></tr><tr></tr><tr><td>B</td><td>2</td></tr></table>",
        "<table><tr><td>A</td><td rowspan=2>1</td></tr><tr><td colspan=2>B</td></tr></table>",
        "<table><tr><td><table><tr><td>12</td></tr></table></td></tr></table>",
        "<table>Cercle</table>\n<table><tr><td>Kayes</td><td>12</td></tr></table>",
        "<table><tr><td>Kayes</td></tr>Ségou</table>",
        "<table></table>",
        "a < b, <td>12</td>, <table 12",
        "| Cercle | 1956 |\n|---|---|\n| Kayes | 12 |",
        wide.as_str(),
    ];
    let cell = |c: &Cell| {
        let (columns, rows) = (c.columns, c.rows);
        serde_json::json!({ "words": c.words, "heading": c.heading, "columns": columns, "rows": rows })
    };
    let cases: Vec<_> = texts
        .iter()
        .map(|text| {
            let tables = stretches(text).into_iter().filter_map(|s| match s {
                Stretch::Table(t) => Some(serde_json::json!({
                    "caption": t.caption,
                    "width": t.width,
                    "rows": t.rows.iter().map(|r| r.iter().map(cell).collect()).collect::<Vec<Vec<_>>>(),
                })),
                Stretch::Words(_) => None,
            });
            serde_json::json!({ "text": text, "tables": tables.collect::<Vec<_>>() })
        })
        .collect();
    kalamu_core::test_support::write_interface_json("src/lib/tableCases.json", &cases).unwrap();
}

/// Whatever a model writes, no word is lost and no two cells share a place.
#[test]
fn no_word_is_lost_whatever_a_model_writes() {
    const PIECES: [&str; 22] = [
        "<table>",
        "<table>",
        "</table>",
        "<tr>",
        "<tr>",
        "</tr>",
        "<td>",
        "<td>",
        "</td>",
        "<th rowspan=\"2\">",
        "<td colspan='3'>",
        "<td rowspan=0>",
        "</th>",
        "<caption>",
        "</caption>",
        "<thead>",
        "</thead>",
        "<br>",
        "K1",
        "É2",
        "\n",
        "&amp;",
    ];
    // Letters no mark holds, once the marks' numbers are taken out.
    let letters = |text: &str| {
        let text = text.replace("rowspan=\"2\"", "");
        let mut words: Vec<char> = text.chars().filter(|c| "KÉ12".contains(*c)).collect();
        words.sort_unstable();
        words
    };
    let mut seed = 1958_u32;
    let mut read = 0;
    for _ in 0..8_000 {
        let mut text = String::from("<table><tr><td>");
        for _ in 0..14 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            text.push_str(PIECES[(seed >> 16) as usize % PIECES.len()]);
        }
        for stretch in stretches(&text) {
            let Stretch::Table(table) = stretch else {
                continue;
            };
            read += 1;
            for row in table.across() {
                let wide = |place: &Place<'_>| match place {
                    Place::Starts(cell) | Place::Covered(cell) => cell.columns,
                    Place::Empty => 1,
                };
                assert_eq!(row.iter().map(wide).sum::<usize>(), table.width, "{text}");
            }
            let placed = table.across().into_iter().flatten();
            let starts = placed.filter(|p| matches!(p, Place::Starts(_))).count();
            assert_eq!(starts, table.rows.iter().flatten().count(), "{text}");
        }
        assert_eq!(letters(&lines(&text)), letters(&text), "{text}");
    }
    assert!(read > 2_000, "only {read} tables");
}
