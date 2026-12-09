//! What a server's model is asked to read in and write: *Reads up to* (Ollama's `num_ctx`) and
//! *Longest answer*, as Kalamu suggests them when a model is added and as each request takes
//! them. The context decides much of the memory a model takes on the server, so the
//! suggestions start from what the server already runs the model with, and the trial asks with
//! a small one ([decision](../../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md),
//! 9 December, from thin evidence: two machines and one model family).

/// *Reads up to* where nothing better is known: an OpenAI-style server that does not say, or a
/// model the configuration lacks.
pub const DEFAULT_CONTEXT: u32 = 8_192;
/// The largest *Reads up to* suggested from a model's trained context, where the server does
/// not say what it runs the model with: a larger context takes memory the machine may not have
/// (`gemma3:4b` took 3.1 GB at 32,768 on a 16 GB PC).
pub const MAX_SUGGESTED_CONTEXT: u32 = 16_384;
/// The longest answer suggested, when the context allows it: a dense page's text, with room.
pub const DEFAULT_ANSWER: u32 = 4_096;
/// The context every request of a model's trial is sent with, whatever *Reads up to* will be:
/// room for its picture and its form, so that trying a model never fails for the memory a
/// larger context takes (an 8 GB Mac ran at 4,096).
pub const TRIAL_CONTEXT: u32 = 4_096;

/// *Reads up to* and *Longest answer* as Kalamu fills them for a model whose trained context is
/// `trained` and which the server runs with `serving` (`num_ctx` in `/api/show`'s
/// `parameters`), both from discovery: what the server runs it with, never above the trained
/// context; else the trained context capped at [`MAX_SUGGESTED_CONTEXT`]; else
/// [`DEFAULT_CONTEXT`]; and [`longest_answer`] of that.
pub fn suggested_limits(trained: Option<u32>, serving: Option<u32>) -> (u32, u32) {
    let trained = trained.filter(|c| *c > 0);
    let context = match (serving.filter(|c| *c > 0), trained) {
        (Some(serving), Some(trained)) => serving.min(trained),
        (Some(serving), None) => serving,
        (None, Some(trained)) => trained.min(MAX_SUGGESTED_CONTEXT),
        (None, None) => DEFAULT_CONTEXT,
    };
    (context, longest_answer(context))
}

/// The longest answer for a context: [`DEFAULT_ANSWER`], or a quarter of the context if smaller,
/// so that it stays below *Reads up to*.
pub fn longest_answer(context: u32) -> u32 {
    (context / 4).clamp(1, DEFAULT_ANSWER)
}

/// What a request is allowed: the context the server is asked to read in, and the longest
/// answer. Decided once per request, and read both by the body and by the settings recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limits {
    pub context: u32,
    pub answer: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_suggested_limits_follow_the_decision() {
        // What the server runs the model with, never above what it was trained on.
        assert_eq!(suggested_limits(Some(131_072), Some(4_096)), (4_096, 1_024));
        assert_eq!(suggested_limits(Some(2_048), Some(4_096)), (2_048, 512));
        assert_eq!(suggested_limits(None, Some(4_096)), (4_096, 1_024));
        // Else the trained context, capped.
        assert_eq!(suggested_limits(Some(131_072), None), (16_384, 4_096));
        assert_eq!(suggested_limits(Some(4_096), None), (4_096, 1_024));
        assert_eq!(suggested_limits(Some(4_096), Some(0)), (4_096, 1_024));
        // Else the default.
        assert_eq!(suggested_limits(None, None), (8_192, 2_048));
        assert_eq!(suggested_limits(Some(0), None), (8_192, 2_048));
        assert_eq!(longest_answer(0), 1);
        // Below *Reads up to*, which the list's checks require.
        for context in [1, 2, 512, 2_048, 16_384, 131_072] {
            assert!(longest_answer(context) < context.max(2));
        }
    }
}
