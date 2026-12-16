//! `models --refresh`: the model list fetched from a stand-in for Kalamu's repository on this
//! computer, never the network; kept and used when newer, left alone when not, and refused
//! when it fails Kalamu's checks.

use std::io::{Read, Write};
use std::net::TcpListener;

use super::*;
use crate::catalog;

/// A stand-in for the repository, answering every request with `body`; its address.
fn repository(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/catalog.json", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut request = Vec::new();
            let mut byte = [0u8; 1];
            while !request.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap_or(0) == 1 {
                request.push(byte[0]);
            }
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    address
}

/// The bundled list under another revision.
fn list(revision: u32) -> String {
    let bundled = kalamu_catalog::Catalog::bundled().revision;
    kalamu_catalog::BUNDLED.replacen(
        &format!("\"revision\": {bundled},"),
        &format!("\"revision\": {revision},"),
        1,
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_newer_list_is_kept_and_used_and_an_older_or_bad_one_is_not() {
    let f = Folder::new();
    let shell = f.shell();
    let kept = f.data().join("catalog.json");
    let current = shell.engine.catalog().revision;

    // The same list: nothing kept.
    catalog::refresh(&shell, &repository(list(current)), OUT)
        .await
        .unwrap();
    assert!(!kept.exists());

    // One that fails Kalamu's checks: refused, the list in use stays.
    let refused = catalog::refresh(&shell, &repository("{ \"models\": 3 }".into()), OUT).await;
    assert!(matches!(refused, Err(CliError::Other(_))), "{refused:?}");
    assert!(!kept.exists());
    assert_eq!(shell.engine.catalog().revision, current);

    // A newer one: kept for the next run, and in use at once.
    catalog::refresh(&shell, &repository(list(current + 1)), OUT)
        .await
        .unwrap();
    assert_eq!(shell.engine.catalog().revision, current + 1);
    assert!(
        std::fs::read_to_string(&kept)
            .unwrap()
            .contains(&format!("\"revision\": {},", current + 1))
    );
    assert!(!crate::headless::catalog::kept_refused(&kept));
    commands::models(&shell, None, OUT).unwrap();
}
