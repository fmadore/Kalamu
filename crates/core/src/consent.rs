//! The researcher's consent to send their files to a provider, as the engine asks it.
//!
//! Consent is the shell's to keep (Settings, written by the app) and the engine's to enforce:
//! every path that makes or starts work whose provider sends off this computer
//! ([`crate::Provider::reach`]) asks here first, so a new command cannot leave the check out.

use crate::ProviderId;

/// What the researcher agreed to, as it stands when it is asked: the shell answers from its
/// settings as they are now, so consent withdrawn (a server's address changed) is refused from
/// the next request on. Read only: the engine never records consent.
pub trait Consents: Send + Sync {
    /// Whether the researcher agreed to send their files to `provider`.
    fn agreed(&self, provider: &ProviderId) -> bool;
}
