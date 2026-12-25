//! A table of a page as TEI's `<table>`: its caption, its rows, and each cell with the rows and
//! columns it covers.

use std::fmt::Write as _;

use super::line_content;
use crate::html_table::{Cell, Table};

pub(super) fn table(x: &mut String, table: &Table) {
    let (rows, columns) = (table.rows.len(), table.width);
    let _ = writeln!(x, "      <table rows=\"{rows}\" cols=\"{columns}\">");
    if !table.caption.is_empty() {
        let _ = writeln!(x, "        <head>{}</head>", words(&table.caption));
    }
    for row in &table.rows {
        x.push_str("        <row>\n");
        for cell in row {
            let _ = writeln!(
                x,
                "          <cell{}>{}</cell>",
                attributes(cell),
                words(&cell.words)
            );
        }
        x.push_str("        </row>\n");
    }
    x.push_str("      </table>\n");
}

fn attributes(cell: &Cell) -> String {
    let mut out = String::new();
    if cell.heading {
        out.push_str(" role=\"label\"");
    }
    for (name, covered) in [("rows", cell.rows), ("cols", cell.columns)] {
        if covered > 1 {
            let _ = write!(out, " {name}=\"{covered}\"");
        }
    }
    out
}

/// Words on one or more lines, as a page's own are written.
fn words(words: &str) -> String {
    let lines: Vec<String> = words.lines().map(line_content).collect();
    lines.join("\n<lb/>")
}
