//! What a comparison table is asked for by name, read as the project's own: a collection, an
//! analysis, one of the ways it read the documents, a column by the label its file heads it
//! with, an answer among those the column offers. A name nothing answers to is refused with what
//! would be understood, so that a slip of the keyboard is never taken for an empty table.

use kalamu_core::{Field, FieldKind};
use kalamu_projects::{
    DecisionWords, MatrixAnalysis, MatrixAnswer, MatrixAsk, MatrixColumn, MatrixColumns,
    MatrixFilter,
};

use super::MatrixArgs;
use crate::exit::CliError;
use crate::projects::Ctx;
use crate::projects::find::{self, refused};

/// The table `asked`, its names found among what the project's analyses are.
pub(super) fn ask(
    ctx: &Ctx,
    project: &str,
    asked: MatrixArgs,
    words: &DecisionWords,
) -> Result<MatrixAsk, CliError> {
    let view = find::view(ctx, project)?;
    let collection = asked
        .collection
        .as_deref()
        .map(|c| find::collection(&view, c))
        .transpose()?;
    let mut ask = MatrixAsk {
        collection,
        tag: asked.tag,
        decision: asked.decision.map(Into::into),
        filter: MatrixFilter {
            words: asked.words.unwrap_or_default(),
            states: asked.states.into_iter().map(Into::into).collect(),
            answers: Vec::new(),
        },
        order: asked.order.into(),
        ..MatrixAsk::of(view.project.id)
    };
    let listed = format!("kalamu-cli projects matrix \"{}\"", view.project.name);
    let compared = |ask: &MatrixAsk| -> Result<Vec<MatrixAnalysis>, CliError> {
        ctx.projects.compared_analyses(ask, words).map_err(refused)
    };
    if !asked.analyses.is_empty() {
        let all = compared(&ask)?;
        for name in &asked.analyses {
            let analysis = find::one(&all, name, "analysis", &listed, names, |a| a.id.clone())?;
            ask.analyses.push(analysis.id.clone());
        }
    }
    let by_name = [
        &asked.stands,
        &asked.columns,
        &asked.without,
        &asked.answers,
    ];
    if by_name.iter().all(|names| names.is_empty()) {
        return Ok(ask);
    }
    let all = compared(&ask)?;
    let shown: Vec<&MatrixAnalysis> = all.iter().filter(|a| a.shown).collect();
    let kinds: Vec<_> = shown.iter().flat_map(|a| &a.kinds).collect();
    for name in &asked.stands {
        let kind = find::one(
            &kinds,
            name,
            "reading",
            &listed,
            |_| Vec::new(),
            |k| k.id.clone(),
        )?;
        ask.stands.push(kind.id.clone());
    }
    let ids = |names: &[String]| -> Result<Vec<String>, CliError> {
        let mut out = Vec::new();
        for name in names {
            let found = columns(&shown, name);
            if found.is_empty() {
                return Err(unknown(&shown, name, &listed));
            }
            out.extend(found.into_iter().map(|c| c.id.clone()));
        }
        Ok(out)
    };
    if !asked.columns.is_empty() {
        ask.columns = MatrixColumns::Only {
            columns: ids(&asked.columns)?,
        };
    } else if !asked.without.is_empty() {
        ask.columns = MatrixColumns::But {
            columns: ids(&asked.without)?,
        };
    }
    for said in &asked.answers {
        ask.filter.answers.push(answer(&shown, said, &listed)?);
    }
    Ok(ask)
}

/// An analysis's names: the prompt's, and with the question it asked, where there is one.
fn names(analysis: &MatrixAnalysis) -> Vec<String> {
    let with = analysis.question.as_deref();
    let with = with.map(|question| format!("{}: {question}", analysis.name));
    [Some(analysis.name.clone()), with]
        .into_iter()
        .flatten()
        .collect()
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The columns of the analyses shown that a name means: by their label, their key or their id,
/// or as a file with several analyses heads them.
fn columns<'a>(shown: &[&'a MatrixAnalysis], name: &str) -> Vec<&'a MatrixColumn> {
    let mut out = Vec::new();
    for analysis in shown {
        let headed = |c: &MatrixColumn| {
            let names = names(analysis);
            let mut names = names.iter();
            names.any(|of| same(&format!("{of}: {}", c.field.label), name))
        };
        out.extend(analysis.columns.iter().filter(|c| {
            same(&c.field.label, name) || same(&c.field.key, name) || same(&c.id, name) || headed(c)
        }));
    }
    out
}

fn unknown(shown: &[&MatrixAnalysis], name: &str, listed: &str) -> CliError {
    let labels: Vec<&str> = shown
        .iter()
        .flat_map(|a| &a.columns)
        .map(|c| c.field.label.trim())
        .collect();
    CliError::NotFound(format!(
        "no column “{}” among those of {}: `{listed}` lists them ({})",
        name.trim(),
        quoted(shown.iter().map(|a| a.name.as_str())),
        labels.join(", ")
    ))
}

fn quoted<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<String> = names.map(|n| format!("“{n}”")).collect();
    names.join(" and ")
}

/// An answer looked for, as `COLUMN=VALUE` or `COLUMN/FIELD=VALUE` says it. The first `=` and
/// the first `/` that leave a column's name before them are taken, as a label may hold either.
fn answer(shown: &[&MatrixAnalysis], said: &str, listed: &str) -> Result<MatrixAnswer, CliError> {
    let cuts = said
        .match_indices('=')
        .map(|(at, _)| (&said[..at], &said[at + 1..]));
    let mut found = cuts.filter_map(|(of, value)| {
        let place = place(shown, of);
        (!place.is_empty()).then_some((place, value.trim()))
    });
    let Some((places, value)) = found.next() else {
        return Err(match said.split_once('=') {
            Some((of, _)) => unknown(shown, of, listed),
            None => CliError::Usage(format!(
                "--answer takes a column, an equals sign and what it says (Methods=Interviews), \
                 not “{said}”"
            )),
        });
    };
    let [(column, own)] = places.as_slice() else {
        let ids: Vec<&str> = places.iter().map(|(c, _)| c.id.as_str()).collect();
        return Err(CliError::Usage(format!(
            "several columns answer to “{}” ({}): name one so",
            said.split('=').next().unwrap_or_default().trim(),
            ids.join(", ")
        )));
    };
    let offers = own.map_or(&column.field, |own| own);
    let value = match (&offers.kind, value) {
        (_, "") => None,
        (FieldKind::Choice { .. } | FieldKind::Choices { .. }, value) => {
            // Every version's choices, not only those of the newest.
            let of = MatrixAnswer::new(column, *own, None).of;
            let offered = column.values.iter().filter(|v| v.of == of);
            let offered: Vec<&str> = offered.map(|v| v.value.as_str()).collect();
            let known = offered.iter().find(|v| same(v, value)).ok_or_else(|| {
                CliError::Usage(format!(
                    "“{value}” is not an answer of “{}”: {}",
                    offers.label.trim(),
                    offered.join(", ")
                ))
            })?;
            Some((*known).to_string())
        }
        (_, value) => Some(value.to_string()),
    };
    Ok(MatrixAnswer::new(column, *own, value))
}

/// The columns, or the fields of their entries, that what stands before an answer means.
fn place<'a>(shown: &[&'a MatrixAnalysis], of: &str) -> Vec<(&'a MatrixColumn, Option<&'a Field>)> {
    let whole = columns(shown, of);
    if !whole.is_empty() {
        return whole.into_iter().map(|c| (c, None)).collect();
    }
    for (at, _) in of.match_indices('/') {
        let own = &of[at + 1..];
        let named = columns(shown, &of[..at]).into_iter().filter_map(|column| {
            let FieldKind::Cited { fields, .. } = &column.field.kind else {
                return None;
            };
            let own = fields
                .iter()
                .find(|f| same(&f.label, own) || same(&f.key, own))?;
            Some((column, Some(own)))
        });
        let named: Vec<_> = named.collect();
        if !named.is_empty() {
            return named;
        }
    }
    Vec::new()
}
