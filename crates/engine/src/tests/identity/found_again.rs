//! What is paid for is found the next time ([`crate::served`]): whatever earlier runs and
//! earlier versions of Kalamu left in the cache, an answer asked for because none could be
//! served is kept where the same ask finds it, and what is served is this model's, whole and as
//! long as it would be now. Held over every short history of runs, not over chosen ones.

use kalamu_core::analysis::FieldValue;
use kalamu_core::{CacheKey, FieldAnswer, Setup, StoredResult};

use super::*;
use crate::served::AskedOf;

/// What an answer kept by an earlier version lacks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lacks {
    Nothing,
    Table,
    /// Every part of it, in a call that refuses such an answer now.
    All,
}

/// A run: what the provider says of its model, the longest answer asked for, and what the
/// answer lacks if one is asked for.
#[derive(Clone, Copy, Debug)]
struct Run {
    digest: Option<&'static str>,
    longest: u32,
    lacks: Lacks,
}

const LIMITS: [u32; 2] = [500, 2_000];

fn runs(lacks: &[Lacks]) -> Vec<Run> {
    let mut runs = Vec::new();
    for longest in LIMITS {
        for digest in [None, Some("aa"), Some("bb")] {
            runs.extend(lacks.iter().map(|&lacks| Run {
                digest,
                longest,
                lacks,
            }));
        }
    }
    runs
}

fn says_nothing(output: &ProcessOutput) -> Option<&'static str> {
    output.fields.is_empty().then_some("nothing said")
}

fn answer(key: &CacheKey, run: Run) -> StoredResult {
    let text = match run.lacks {
        Lacks::Table => "[tbl-0.html](tbl-0.html)",
        _ => "words",
    };
    let said = FieldAnswer {
        key: "summary".into(),
        value: FieldValue::Text("words".into()),
        reason: None,
        inferred: None,
        context: None,
    };
    StoredResult {
        cache_key: key.0.clone(),
        provider: ProviderId::new(PULLED),
        model: MODEL.into(),
        output: ProcessOutput {
            text: text.into(),
            truncated: run.longest < WHOLE_FROM,
            fields: Vec::from_iter((run.lacks != Lacks::All).then_some(said)),
            ..ProcessOutput::default()
        },
        request: vec![RequestSetting::new("max_tokens", run.longest)],
        cost_usd: None,
        duration_ms: 1,
        created_at: Timestamp::now(),
        read_on: kalamu_core::ReadOn::of(
            None,
            run.digest.map(|digest| ModelIdentity {
                digest: Some(digest.into()),
                ..ModelIdentity::default()
            }),
        ),
    }
}

#[tokio::test]
async fn an_answer_paid_for_is_found_the_next_time_whatever_came_before() {
    let b = bench(None, LIMITS[0]);
    let setup = Setup {
        provider: ProviderId::new(PULLED),
        model: MODEL.into(),
        ..Setup::imported()
    };
    let of = AskedOf::setup(Task::TextExtraction, &setup).refusing(Some(says_nothing));
    let earlier = runs(&[Lacks::Nothing, Lacks::Table, Lacks::All]);
    let now = runs(&[Lacks::Nothing]);
    let catalogs = LIMITS.map(catalog);
    let mut longest = LIMITS[0];
    let mut histories = 0;
    for &first in &earlier {
        for &second in &now {
            for &third in &now {
                histories += 1;
                let key = CacheKey(format!("history{histories}"));
                let history = [first, second, third, second];
                for (n, run) in history.into_iter().enumerate() {
                    if run.longest != longest {
                        longest = run.longest;
                        let at = LIMITS.iter().position(|l| *l == longest).unwrap_or(0);
                        b.engine.set_catalog(catalogs[at].clone());
                    }
                    let mut asked = 0;
                    let (slot, served) = loop {
                        let (under, held) = b
                            .engine
                            .served(of, &key, run.digest)
                            .unwrap_or_else(|e| panic!("{e}"));
                        if let Some(held) = held {
                            break (under, held);
                        }
                        asked += 1;
                        // One that lacks something is asked for once more, whole then.
                        let whole = Run {
                            lacks: Lacks::Nothing,
                            ..run
                        };
                        let given = answer(&under, if asked == 1 { run } else { whole });
                        b.store.put_result(&given).unwrap_or_else(|e| panic!("{e}"));
                        let most = if run.lacks == Lacks::Nothing { 1 } else { 2 };
                        assert!(asked <= most, "paid again: {run:?} in {history:?}");
                    };
                    assert!(served.made_by(run.digest), "{run:?} in {history:?}");
                    assert!(served.serves(Some(longest)), "{run:?} in {history:?}");
                    assert!(!served.lacks_a_table(), "{run:?} in {history:?}");
                    assert_eq!(says_nothing(&served.output), None, "{run:?} in {history:?}");
                    // Found too once the first answer is cleared with those no job holds.
                    let alone = CacheKey(format!("alone{histories}n{n}"));
                    let cache_key = slot.0.replace(&key.0, &alone.0);
                    let put = b.store.put_result(&StoredResult {
                        cache_key,
                        ..served
                    });
                    assert!(put.is_ok());
                    let found = b.engine.served(of, &alone, run.digest);
                    assert!(found.is_ok_and(|(_, held)| held.is_some()), "{history:?}");
                }
            }
        }
    }
    assert_eq!(histories, 18 * 6 * 6);
}
