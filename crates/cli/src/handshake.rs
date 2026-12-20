//! How the app and `kalamu-cli` prove to each other, before anything is handed over, that each
//! holds the token the app wrote in `kalamu-ipc.json` at this launch ([`crate::ipc`]).
//!
//! The token itself never crosses the channel. Each end sends a nonce of its own; each answers
//! with an HMAC-SHA-256 of both nonces under the token, with a label of its own so that neither
//! proof can be played back as the other. The client checks the app's proof before it sends its
//! arguments, its working directory or anything piped to it (a key, for `keys save`): a program
//! that merely took the port a crashed app left in a stale file learns nothing. The app checks
//! the client's proof before it runs, or even reads, a command.

use sha2::{Digest, Sha256};
use uuid::Uuid;

/// What each proof is labelled with, so that one end's proof is never the other's.
const APP: &str = "kalamu-ipc app";
const COMMAND_LINE: &str = "kalamu-ipc command line";

/// SHA-256's block, in bytes: what HMAC pads its key to.
const BLOCK: usize = 64;

/// A value never used before: 244 random bits, in hexadecimal. A launch's token, and each
/// connection's two nonces.
pub fn fresh() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

/// HMAC-SHA-256 (RFC 2104) of `message` under `key`.
fn hmac(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; BLOCK];
    if key.len() > BLOCK {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(block.map(|b| b ^ 0x36));
    inner.update(message);
    let mut outer = Sha256::new();
    outer.update(block.map(|b| b ^ 0x5c));
    outer.update(inner.finalize());
    outer.finalize().into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn proof(token: &str, label: &str, client_nonce: &str, app_nonce: &str) -> String {
    // The lengths are said, so that no two pairs of nonces make the same message.
    let message = format!(
        "{label}\n{}\n{client_nonce}\n{}\n{app_nonce}",
        client_nonce.len(),
        app_nonce.len()
    );
    hex(&hmac(token.as_bytes(), message.as_bytes()))
}

/// The app's proof that it holds `token`, for this connection's two nonces.
pub fn app_proof(token: &str, client_nonce: &str, app_nonce: &str) -> String {
    proof(token, APP, client_nonce, app_nonce)
}

/// The command line's proof that it holds `token`, for this connection's two nonces.
pub fn client_proof(token: &str, client_nonce: &str, app_nonce: &str) -> String {
    proof(token, COMMAND_LINE, client_nonce, app_nonce)
}

/// Whether two proofs are the same, in a time that does not depend on where they differ.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 4231's first two test cases, and its sixth (a key longer than a block).
    #[test]
    fn hmac_sha256_is_the_standards() {
        assert_eq!(
            hex(&hmac(&[0x0b; 20], b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        assert_eq!(
            hex(&hmac(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            hex(&hmac(
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn a_proof_holds_for_one_token_one_end_and_one_connection_only() {
        let token = fresh();
        let (client, app) = (fresh(), fresh());
        let proved = app_proof(&token, &client, &app);
        assert!(same(&proved, &app_proof(&token, &client, &app)));
        // Another token, the other end's label, another connection's nonces.
        assert!(!same(&proved, &app_proof(&fresh(), &client, &app)));
        assert!(!same(&proved, &client_proof(&token, &client, &app)));
        assert!(!same(&proved, &app_proof(&token, &fresh(), &app)));
        assert!(!same(&proved, &app_proof(&token, &client, &fresh())));
        // Nonces that only join the same way are told apart.
        assert_ne!(app_proof(&token, "ab", "c"), app_proof(&token, "a", "bc"));
        assert!(!same("abc", "abcd"));
    }
}
