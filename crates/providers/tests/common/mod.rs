//! What the tests of a server on this computer share.

use wiremock::MockServer;

/// A stand-in for a server on this computer, for one test alone. `MockServer::start()` lends the
/// same servers from one test to the next, and every server on this computer is asked through
/// one client for the whole program (`own::address::client_for`): a test could be handed a
/// connection that ends with the test before it, whose runtime it belongs to, and fail with
/// "error sending request".
pub async fn server_here() -> MockServer {
    MockServer::builder().start().await
}
