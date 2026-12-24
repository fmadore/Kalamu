//! Why a provider's call failed, sorted by what the engine should do about it.

use std::collections::BTreeMap;
use std::time::Duration;

use thiserror::Error;

use crate::{CutReason, FailureReason, Usage};

/// Why a call failed, sorted by what the engine should do about it.
#[derive(Debug, Clone, Error, PartialEq)]
pub enum ProviderError {
    #[error("The API key was rejected: {0}")]
    Auth(String),
    /// Out of credit or over a daily quota: retrying the next piece will fail too.
    #[error("The provider account has no credit or quota left: {0}")]
    QuotaExhausted(String),
    #[error("The provider's rate limit was reached: {message}")]
    RateLimited {
        retry_after: Option<Duration>,
        message: String,
    },
    #[error("Temporary problem reaching the provider: {0}")]
    Transient(String),
    /// No connection could be made: the request never reached the provider, so nothing was
    /// billed. Several in a row pause the job until a request passes again.
    #[error("The provider could not be reached: {0}")]
    Unreachable(String),
    /// A proxy or a firewall between this computer and the provider answered in its place: the
    /// key was not checked, and every further call would be stopped the same way.
    #[error("{0}")]
    Proxy(String),
    /// A filter or the model declined. `usage` is what the provider reported consuming before
    /// it stopped, when it did, which the engine adds to the job's cost.
    #[error("The provider refused to return this text: {reason}")]
    Blocked {
        reason: String,
        usage: Option<Usage>,
    },
    #[error("The provider rejected the request: {0}")]
    InvalidRequest(String),
    #[error("Not supported: {0}")]
    Unsupported(String),
    #[error("Unexpected response from the provider: {0}")]
    Other(String),
    /// An analysis answer that breaks its schema; another try usually gives a good one. The
    /// provider billed it all the same: `usage` is what it consumed, which the engine adds to
    /// the job's cost.
    #[error("The answer did not fit the analysis: {reason}")]
    InvalidAnswer { reason: String, usage: Usage },
    /// A structured answer the model stopped writing before its end, so it cannot be read: at
    /// its output limit, or stopped by a filter or for another reason the provider gave.
    /// Asking again would stop at the same place and be billed again; `usage` is what this one
    /// consumed, which the engine adds to the job's cost. Also any answer Kalamu stopped for
    /// repeating itself ([`CutReason::Repetition`]), a page's included: nothing of it is kept,
    /// and the researcher reads it again by hand, rather than the engine at once.
    #[error("{}", cut_off_message(*reason))]
    CutOff { usage: Usage, reason: CutReason },
    /// An answer the provider wrote and billed, of which nothing can be kept: it holds no text,
    /// or covers only part of what was sent. Asked again at once it would most often come back the
    /// same and be billed again, so the piece fails with `reason`; `usage` is what it consumed,
    /// which the engine adds to the job's cost.
    #[error("The provider's answer could not be used: {reason}")]
    Unusable { reason: String, usage: Usage },
    /// An offline engine whose model has not been downloaded.
    #[error("Not installed: {0}")]
    NotInstalled(String),
    /// A model its provider no longer serves, asked for a piece Kalamu no longer keeps the
    /// earlier answer of (a comparison's set-up copied from finished work, its results cleared
    /// since): nothing is sent, and the piece fails saying so. The field is the model's name.
    #[error(
        "{0} is no longer served by its provider, and its earlier answer for this part is no \
         longer kept, so it cannot be read again"
    )]
    Retired(String),
    /// Stopped part-way because the job was paused or cancelled; the piece is done again later.
    #[error("Stopped before the end")]
    Interrupted,
    /// An offline engine ran short of memory, most often the graphics processor's (Metal's
    /// `kIOGPUCommandBufferCallbackErrorOutOfMemory`, Vulkan's `ErrorOutOfDeviceMemory`). The
    /// field is the engine's own line, for the log; the researcher reads what to do (#380).
    #[error(
        "The computer ran short of memory, or of graphics memory, for the offline model. Close \
         other apps, then click Retry failed pages"
    )]
    OutOfMemory(String),
}

/// What [`ProviderError::CutOff`] says, by why the answer stopped.
fn cut_off_message(reason: CutReason) -> &'static str {
    match reason {
        CutReason::Limit => {
            "The answer stopped at the model's output limit before it was complete: send fewer \
             pages in each call, ask for fewer or shorter fields, or choose a model that can \
             write a longer answer"
        }
        CutReason::Filter => {
            "The provider's filter stopped the answer before it was complete, so it cannot be \
             read: the provider will not write about something in this text; try another model \
             or provider"
        }
        CutReason::Other => {
            "The provider stopped the answer before it was complete, for a reason other than \
             the output limit, so it cannot be read: try again later, or choose another model"
        }
        CutReason::Repetition => {
            "The model wrote the same words over and over, so Kalamu stopped its answer before \
             the longest answer and kept nothing of it: try another model, or turn or crop the \
             page so that it is easier to read, then click Retry failed pages"
        }
    }
}

impl ProviderError {
    /// A stable id the interface translates (`provider.rate_limited`…).
    pub fn code(&self) -> &'static str {
        match self {
            Self::Auth(_) => "provider.auth",
            Self::QuotaExhausted(_) => "provider.quota",
            Self::RateLimited { .. } => "provider.rate_limited",
            Self::Transient(_) => "provider.transient",
            Self::Unreachable(_) => "provider.unreachable",
            Self::Proxy(_) => "provider.proxy",
            Self::Blocked { .. } => "provider.blocked",
            Self::InvalidRequest(_) => "provider.invalid_request",
            Self::Unsupported(_) => "provider.unsupported",
            Self::Other(_) => "provider.other",
            Self::InvalidAnswer { .. } => "provider.invalid_answer",
            Self::Unusable { .. } => "provider.unusable",
            Self::CutOff { reason, .. } => match reason {
                CutReason::Limit => "provider.cut_off",
                CutReason::Filter => "provider.cut_off_filter",
                CutReason::Other => "provider.cut_off_other",
                CutReason::Repetition => "provider.cut_off_repetition",
            },
            Self::NotInstalled(_) => "provider.not_installed",
            Self::Retired(_) => "provider.retired_unkept",
            Self::Interrupted => "provider.interrupted",
            Self::OutOfMemory(_) => "provider.out_of_memory",
        }
    }

    /// The failure as the interface words it: [`Self::code`], with the technical part the
    /// provider gave (its message, a reason) as the detail, never Kalamu's own English sentence.
    /// An offline engine's line for the log stays out; a model no longer served is named.
    pub fn reason(&self) -> FailureReason {
        let detail = match self {
            Self::Auth(s)
            | Self::QuotaExhausted(s)
            | Self::Transient(s)
            | Self::Unreachable(s)
            | Self::InvalidRequest(s)
            | Self::Unsupported(s)
            | Self::Other(s)
            | Self::NotInstalled(s) => Some(s.as_str()),
            Self::RateLimited { message, .. } => Some(message.as_str()),
            Self::Blocked { reason, .. }
            | Self::InvalidAnswer { reason, .. }
            | Self::Unusable { reason, .. } => Some(reason.as_str()),
            // A whole sentence in English, naming the provider: the id's sentence says it.
            Self::Proxy(_)
            | Self::CutOff { .. }
            | Self::Retired(_)
            | Self::Interrupted
            | Self::OutOfMemory(_) => None,
        };
        let params = match self {
            Self::Retired(model) => Some(BTreeMap::from([("model".to_string(), model.clone())])),
            _ => None,
        };
        FailureReason {
            id: self.code().to_string(),
            detail: detail
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(str::to_string),
            params,
        }
    }

    /// Worth trying again after a delay.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited { .. }
                | Self::Transient(_)
                | Self::Unreachable(_)
                | Self::InvalidAnswer { .. }
        )
    }

    /// What a failed call was billed for: an answer the provider wrote but the engine could
    /// not keep, or one a filter stopped after the provider counted its tokens. Other failures
    /// were refused before the model answered.
    pub fn billed(&self) -> Option<&Usage> {
        match self {
            Self::InvalidAnswer { usage, .. }
            | Self::CutOff { usage, .. }
            | Self::Unusable { usage, .. } => Some(usage),
            Self::Blocked { usage, .. } => usage.as_ref(),
            _ => None,
        }
    }

    /// What a failed call was billed for, to mark it as billed at a batch's price.
    pub fn billed_mut(&mut self) -> Option<&mut Usage> {
        match self {
            Self::InvalidAnswer { usage, .. }
            | Self::CutOff { usage, .. }
            | Self::Unusable { usage, .. } => Some(usage),
            Self::Blocked { usage, .. } => usage.as_mut(),
            _ => None,
        }
    }

    /// A refusal with nothing reported consumed.
    pub fn blocked(reason: impl Into<String>) -> Self {
        Self::Blocked {
            reason: reason.into(),
            usage: None,
        }
    }

    /// The failure will not change on retry and affects every piece (stop the job).
    pub fn is_fatal_for_job(&self) -> bool {
        matches!(
            self,
            Self::Auth(_) | Self::QuotaExhausted(_) | Self::NotInstalled(_) | Self::Proxy(_)
        )
    }
}
