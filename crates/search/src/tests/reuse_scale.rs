//! What finding reused passages costs and misses on a real collection, a line of JSON for each
//! article (`id`, `title`, `paper`, `date`, `text`):
//! `KALAMU_REUSE_ARTICLES=articles.jsonl cargo test -p kalamu-search --release -- --ignored
//! --nocapture reuse_scale`. With `KALAMU_REUSE_OUT`, what each article asked about shares is
//! written there, a line of JSON for each.

use std::collections::HashMap;
use std::io::Write;
use std::time::{Duration, Instant};

use super::*;

/// The most memory the process has held, in megabytes, where the system says it.
fn peak_mb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024)
}

/// A text cut at line breaks into pages of a newspaper's length, as a whole issue is read.
fn pages(text: &str) -> Vec<&str> {
    const PAGE: usize = 6_000;
    let mut out = Vec::new();
    let mut rest = text;
    while rest.len() > 2 * PAGE {
        let Some(at) = rest.bytes().skip(PAGE).position(|b| b == b'\n') else {
            break;
        };
        let (page, after) = rest.split_at(PAGE + at);
        out.push(page);
        rest = after;
    }
    out.push(rest);
    out
}

#[test]
#[ignore = "measures a collection given by KALAMU_REUSE_ARTICLES; run on demand"]
fn reuse_scale() {
    let path = std::env::var("KALAMU_REUSE_ARTICLES").expect("KALAMU_REUSE_ARTICLES");
    let every: usize = std::env::var("KALAMU_REUSE_EVERY")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(50);
    let least: u32 = std::env::var("KALAMU_REUSE_LEAST")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(15);
    let mut out = std::env::var("KALAMU_REUSE_OUT")
        .ok()
        .map(|path| std::fs::File::create(path).unwrap());
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(SqliteStore::open(&dir.path().join("jobs.sqlite")).unwrap());
    let index = Arc::new(SqliteIndex::open(&dir.path().join("search.sqlite")).unwrap());
    let f = Fixture::on(store, index);
    let mut articles: Vec<(String, DocumentId)> = Vec::new();
    let t = Instant::now();
    let read = std::fs::read_to_string(path).unwrap();
    for line in read.lines() {
        let article: serde_json::Value = serde_json::from_str(line).unwrap();
        let said = |key: &str| article[key].as_str().unwrap_or_default().to_string();
        let d = f.document(&said("title"), InputKind::Pdf);
        let text = said("text");
        f.extraction(&d, &pages(&text));
        articles.push((said("id"), d.0));
    }
    println!("{} articles put in {:.1?}", articles.len(), t.elapsed());
    let t = Instant::now();
    f.find(&request("pèlerinage"));
    println!("indexed in {:.1?}; {:?} MB", t.elapsed(), peak_mb());

    let ids: HashMap<DocumentId, &str> = articles.iter().map(|(id, d)| (*d, id.as_str())).collect();
    let t = Instant::now();
    let texts = f
        .search
        .texts(f.project, &TextScope::default(), &never, &quiet)
        .unwrap();
    let chosen = t.elapsed();
    let t = Instant::now();
    let mut words = 0;
    f.index
        .visit(&[], &texts.jobs, &mut |passage| {
            words += passage.words;
            true
        })
        .unwrap();
    println!(
        "readings chosen in {chosen:.2?}, {words} words read in {:.2?}",
        t.elapsed()
    );
    // The articles named, an id on each line, or one in so many.
    let named = std::env::var("KALAMU_REUSE_ASK").ok().map(|path| {
        let named = std::fs::read_to_string(path).unwrap();
        named.lines().map(str::to_string).collect::<Vec<_>>()
    });
    let asked = articles.iter().enumerate().filter(|(n, (id, _))| {
        named
            .as_ref()
            .map_or(n % every == 0, |named| named.contains(id))
    });
    let mut took: Vec<Duration> = Vec::new();
    for (_, (id, document)) in asked {
        let request = ReuseRequest {
            document: *document,
            passage: None,
            scope: TextScope::default(),
            least: Some(least),
        };
        let t = Instant::now();
        let report = match f.search.reused(f.project, &request, &never, &quiet) {
            Ok(report) => report,
            Err(SearchError::PassageShort { .. }) => continue,
            Err(e) => panic!("{id}: {e}"),
        };
        took.push(t.elapsed());
        if let Some(out) = &mut out {
            let passages: Vec<serde_json::Value> = report
                .passages
                .iter()
                .map(|p| {
                    let said = |own: bool| {
                        let text = p.stretches.iter();
                        text.map(|s| if own { &*s.own } else { &*s.other })
                            .collect::<String>()
                    };
                    serde_json::json!({
                        "other": ids[&p.other.document_id], "shared": p.shared, "near": p.near,
                        "longest": p.longest, "also": p.also_in,
                        "own_share": p.own.share, "other_share": p.other.share,
                        "own": said(true), "text": said(false), "stretches": p.stretches,
                        "before": [p.own.before, p.other.before],
                        "after": [p.own.after, p.other.after],
                    })
                })
                .collect();
            let line = serde_json::json!({ "id": id, "words": report.words,
                "found": report.found, "passages": passages });
            writeln!(out, "{line}").unwrap();
        }
    }
    took.sort();
    println!(
        "{} articles looked for among {}: half in {:.2?} or less, the slowest {:.2?}; {:?} MB",
        took.len(),
        articles.len(),
        took[took.len() / 2],
        took[took.len() - 1],
        peak_mb()
    );
}
