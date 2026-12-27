//! The answers that came in a project file, and the requests they may answer.
//!
//! A project file is often someone else's, and nothing in it proves that a model gave the
//! answers it holds. The jobs that came with them need them, to be reviewed, exported and
//! resumed without paying again; any other job must ask its own model. So an answer is kept,
//! once its file is opened, under a key of its own: the key it had, followed by `~` and the
//! project it came in as ([`CacheKey::brought`]). The jobs that came with it hold that key. A
//! request made here makes a key without a mark, which never finds it.
//!
//! A project opened, saved and opened again takes a second mark after the first: two answers of
//! one file never meet, and the key an answer had in the file is the one before its last mark.
//!
//! What is written here from such answers is kept apart in the same way: a second step's key is
//! made from its parts' keys, their marks included ([`CacheKey::combined`]), so a step that read
//! a file's text never answers for one that read what a model gave here.

use crate::{CacheKey, ProjectId};

/// What separates a key from a project its answer came in as.
const BROUGHT: char = '~';

impl CacheKey {
    /// The key an answer of a project file is kept under once the file is opened as `project`:
    /// the one it has in the file, marked. The project's identifier is written without dashes,
    /// so opening the next file never takes it for one of that file's own.
    pub fn brought(&self, project: ProjectId) -> Self {
        Self(format!("{}{BROUGHT}{}", self.0, project.0.simple()))
    }
}

/// The key without the marks of the projects its answer came in as.
pub fn own_of(key: &str) -> &str {
    key.split_once(BROUGHT).map_or(key, |(own, _)| own)
}

/// The marks of the projects its answer came in as, the first one first, as they end the key;
/// empty for an answer asked for here.
pub fn marks_of(key: &str) -> &str {
    &key[own_of(key).len()..]
}

/// Whether the answer kept under `key` came in a project file.
pub fn is_brought(key: &str) -> bool {
    key.contains(BROUGHT)
}

/// The keys a second step may have come in under with its parts, kept here under `parts`: for
/// each, the key the step had, without what may follow it, and the marks it took. Every answer of
/// a file takes the same mark as it comes in, so the marks off, `made` gives from the parts' keys
/// the one the step had where it was asked. None when a part did not come in a file.
pub fn steps_of(
    parts: &[String],
    made: impl Fn(&[String]) -> CacheKey,
) -> impl Iterator<Item = (CacheKey, &str)> {
    let all = parts.first().map_or("", |first| marks_of(first));
    let starts: Vec<usize> = all.match_indices(BROUGHT).map(|(at, _)| at).collect();
    starts.into_iter().filter_map(move |at| {
        let marks = &all[at..];
        let there: Vec<String> = parts
            .iter()
            .map(|part| part.strip_suffix(marks).map(str::to_string))
            .collect::<Option<_>>()?;
        Some((made(&there), marks))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cut_off::base_of;
    use crate::fingerprint::sha256_hex;
    use crate::identity::root_of;

    fn key(text: &str) -> CacheKey {
        CacheKey(text.into())
    }

    /// A step's key as [`CacheKey::combined`] makes one: from its parts' keys as they are.
    fn made(parts: &[String]) -> CacheKey {
        CacheKey(sha256_hex(parts.join(" ").as_bytes()))
    }

    #[test]
    fn a_marked_key_is_never_the_one_a_request_makes() {
        let (here, there) = (ProjectId::new(), ProjectId::new());
        let once = key("abc").brought(here);
        let twice = once.brought(there);
        assert_ne!(once, key("abc"));
        assert_ne!(once, key("abc").brought(there), "each opening has its own");
        for marked in [&once, &twice] {
            assert!(is_brought(&marked.0));
            assert_eq!(own_of(&marked.0), "abc");
            assert_eq!(marked.root(), "abc", "the request it answered is known");
        }
        assert!(!is_brought("abc"));
        assert_eq!(marks_of("abc"), "");
        assert_eq!(
            twice.0.strip_prefix(&once.0),
            Some(marks_of(&key("").brought(there).0)),
            "the key it had in the file is the one before its last mark"
        );
        assert!(
            !once.0.contains('-'),
            "no identifier another file could hold"
        );
    }

    #[test]
    fn an_answer_read_again_here_leaves_the_mark() {
        let marked = key("abc")
            .identified("d1")
            .longer(200)
            .brought(ProjectId::new());
        assert_eq!(root_of(&marked.0), "abc");
        assert_eq!(base_of(&marked.0), "abc@d1");
        assert_eq!(marked.longer(8192).0, "abc@d1+8192");
        assert_eq!(marked.identified("d2").0, "abc@d2");
        assert_eq!(marked.with_tables().0, "abc@tables");
    }

    #[test]
    fn a_step_is_known_by_the_parts_that_came_with_it() {
        let (first, second) = (ProjectId::new(), ProjectId::new());
        let own = ["a".to_string(), "b+200".to_string()];
        let in_file = |parts: &[String], project| -> Vec<String> {
            let marked = parts.iter().map(|p| key(p).brought(project).0);
            marked.collect()
        };
        let once = in_file(&own, first);
        // Asked where its parts were read, then brought with them, once or twice.
        let step = made(&own);
        let there: Vec<_> = steps_of(&once, made).collect();
        assert_eq!(there.len(), 1);
        assert_eq!(there[0].0, step);
        assert_eq!(format!("{}{}", step.0, there[0].1), step.brought(first).0);
        // Asked in the opened project of the parts it holds, then brought in turn.
        let twice = in_file(&once, second);
        let here = made(&once);
        assert_ne!(here, step, "what a file's text gave is kept apart");
        let known: Vec<String> = steps_of(&twice, made)
            .map(|(root, marks)| format!("{}{marks}", root.0))
            .collect();
        assert_eq!(
            known,
            [
                step.brought(first).brought(second).0,
                here.brought(second).0
            ]
        );
        // A part read again here did not come with the others.
        let mixed = ["a".to_string(), once[1].clone()];
        assert_eq!(steps_of(&mixed, made).count(), 0);
        assert_eq!(steps_of(&[once[0].clone(), "b".into()], made).count(), 0);
        assert_eq!(steps_of(&own, made).count(), 0);
        assert_eq!(steps_of(&[], made).count(), 0);
    }
}
