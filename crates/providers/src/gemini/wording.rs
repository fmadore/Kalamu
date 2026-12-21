//! Gemini's refusals and stops in words a researcher can act on: why it returned nothing, why
//! an answer was cut, and what its refusals of a YouTube link mean.

use kalamu_core::{CutReason, ProviderError};

/// Why Gemini returned nothing, in words a researcher can act on. The safety filters Kalamu can
/// turn off are off already; these refusals come from checks no request setting reaches, so the
/// way on is another model.
pub(super) fn refusal(reason: &str) -> String {
    let what = match reason {
        "OTHER" => "Gemini gave no reason (OTHER), and no setting changes this".to_string(),
        other => refused_for(other).unwrap_or_else(|| format!("Gemini returned no text ({other})")),
    };
    format!("{what}. Try another model, such as Claude or Mistral")
}

/// Why Google refused content, for the reasons it names: its terms, or its own safety check.
fn refused_for(reason: &str) -> Option<String> {
    match reason {
        "PROHIBITED_CONTENT" | "BLOCKLIST" | "SPII" => {
            Some(format!("Gemini's terms rule out this content ({reason})"))
        }
        "SAFETY" | "IMAGE_SAFETY" | "CONTENT_BLOCKED" => {
            Some(format!("Gemini's own safety check stopped it ({reason})"))
        }
        _ => None,
    }
}

/// Why Google's Decisions API refused a piece, in the words of [`refusal`]: the Decisions API
/// has no safety setting at all, so nothing in Kalamu changes it, and no other model answers a
/// quick decision yet.
pub(super) fn decision_refusal(reason: &str) -> String {
    let what = refused_for(reason)
        .unwrap_or_else(|| format!("Gemini refused to decide on this content ({reason})"));
    format!("{what}. No setting changes this, so this part is left without answers")
}

/// Why an answer that stopped before its end did: the output limit (`MAX_TOKENS`,
/// `CONTINUATION`), one of Gemini's filters, or another reason (`LANGUAGE`, `OTHER`…).
pub(super) fn cut_reason(finish: &str) -> CutReason {
    match finish {
        "SAFETY"
        | "RECITATION"
        | "BLOCKLIST"
        | "PROHIBITED_CONTENT"
        | "SPII"
        | "IMAGE_SAFETY"
        | "IMAGE_PROHIBITED_CONTENT"
        | "IMAGE_RECITATION" => CutReason::Filter,
        "MAX_TOKENS" | "CONTINUATION" | "STOP" | "FINISH_REASON_UNSPECIFIED" => CutReason::Limit,
        _ => CutReason::Other,
    }
}

/// Gemini's refusals of a YouTube link, in words a researcher can act on. A private video comes
/// back as "permission denied", which must not read as a rejected key and stop the job.
pub(super) fn youtube_error(err: ProviderError) -> ProviderError {
    let message = match &err {
        ProviderError::Auth(m) | ProviderError::InvalidRequest(m) | ProviderError::Other(m) => m,
        ProviderError::QuotaExhausted(m) => {
            let lower = m.to_lowercase();
            return if lower.contains("youtube") || lower.contains("video") {
                ProviderError::QuotaExhausted(
                    "the free tier's daily allowance of YouTube video (8 hours) is used up; try again tomorrow or use a key on a paid plan"
                        .into(),
                )
            } else {
                err
            };
        }
        _ => return err,
    };
    let lower = message.to_lowercase();
    if lower.contains("api key") || lower.contains("api_key") {
        return err;
    }
    if lower.contains("private") || lower.contains("unlisted") || lower.contains("permission") {
        ProviderError::InvalidRequest(
            "this video is private or unlisted; Gemini reads public videos only".into(),
        )
    } else if lower.contains("not found")
        || lower.contains("unavailable")
        || lower.contains("removed")
        || lower.contains("does not exist")
    {
        ProviderError::InvalidRequest(
            "this video is not available on YouTube; it may have been removed".into(),
        )
    } else if lower.contains("token") && (lower.contains("exceed") || lower.contains("maximum")) {
        ProviderError::InvalidRequest(
            "this video is too long for the model to read in one request".into(),
        )
    } else if let ProviderError::Auth(m) = err {
        // A 403 that does not mention the key concerns the video, not the account.
        ProviderError::InvalidRequest(m)
    } else {
        err
    }
}
