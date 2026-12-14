//! Requests against a stand-in library on this computer: never a real one.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

#[tokio::test]
async fn a_server_that_asks_to_wait_is_waited_for_then_read() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/m.json"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "2"))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/m.json"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(
                std::fs::read(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/p3-collection.json"
                ))
                .unwrap(),
                "application/ld+json",
            ),
        )
        .expect(1)
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let read = library
        .read(&format!("{}/m.json", server.uri()), &["en".to_string()])
        .await
        .unwrap();
    assert!(matches!(read, LibraryRead::Collection(c) if c.parts.len() == 5));
}

#[tokio::test]
async fn a_refusal_and_a_missing_address_are_said_plainly_and_not_asked_again() {
    let server = MockServer::start().await;
    Mock::given(path("/private.json"))
        .respond_with(ResponseTemplate::new(403))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/gone.json"))
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let languages = ["en".to_string()];
    assert_eq!(
        library
            .read(&format!("{}/private.json", server.uri()), &languages)
            .await,
        Err(IiifError::Refused(403))
    );
    assert_eq!(
        library
            .read(&format!("{}/gone.json", server.uri()), &languages)
            .await,
        Err(IiifError::NotFound(404))
    );
}

#[tokio::test]
async fn a_server_still_busy_after_a_few_tries_is_left_for_later() {
    let server = MockServer::start().await;
    Mock::given(path("/busy.json"))
        .respond_with(ResponseTemplate::new(503))
        .expect(4)
        .mount(&server)
        .await;
    // Asking to wait longer than Kalamu waits stops at once.
    Mock::given(path("/later.json"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "3600"))
        .expect(1)
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let languages = ["en".to_string()];
    assert_eq!(
        library
            .read(&format!("{}/busy.json", server.uri()), &languages)
            .await,
        Err(IiifError::Busy)
    );
    assert_eq!(
        library
            .read(&format!("{}/later.json", server.uri()), &languages)
            .await,
        Err(IiifError::Busy)
    );
}

#[tokio::test]
async fn an_answer_past_its_bound_is_not_read_further() {
    let server = MockServer::start().await;
    Mock::given(path("/huge.json"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![b' '; 3 * 1024 * 1024]))
        .mount(&server)
        .await;
    let library = Library::for_tests();
    assert_eq!(
        library
            .small(&format!("{}/huge.json", server.uri()))
            .await
            .map(|f| f.bytes.len()),
        Err(IiifError::TooLarge(2))
    );
}

#[tokio::test]
async fn the_apps_client_refuses_what_the_address_rule_refuses_before_any_request() {
    let library = Library::new("0.0.0");
    let languages = ["en".to_string()];
    for address in [
        "https://localhost/m.json",
        "https://192.168.1.10/m.json",
        "file:///etc/passwd",
    ] {
        assert!(
            library.read(address, &languages).await.is_err(),
            "{address}"
        );
    }
}

#[tokio::test]
async fn a_name_that_leads_here_is_refused_before_a_proxy_could_ask_it() {
    // `localhost` is looked up on every system, to this computer.
    let here = Url::parse("https://localhost/m.json").unwrap();
    assert!(leads_here(&here).await);
    // A name that cannot be looked up is left to the proxy; an address is judged as written.
    let unknown = Url::parse("https://nothing.invalid/m.json").unwrap();
    assert!(!leads_here(&unknown).await);
    let literal = Url::parse("https://93.184.215.14/m.json").unwrap();
    assert!(!leads_here(&literal).await);
}

/// A redirect is followed by Kalamu, each address it leads to judged as the first one is: a
/// hop to a name that leads to this computer is refused before it is asked, which a proxy,
/// resolving names itself, would not refuse; and a loop ends.
#[tokio::test]
async fn each_redirect_is_judged_as_the_first_address_is() {
    let server = MockServer::start().await;
    Mock::given(path("/old.json"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", "/m.json"))
        .mount(&server)
        .await;
    Mock::given(path("/m.json"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(
                std::fs::read(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/p3-collection.json"
                ))
                .unwrap(),
                "application/ld+json",
            ),
        )
        .mount(&server)
        .await;
    let port = server.address().port();
    Mock::given(path("/inside.json"))
        .respond_with(ResponseTemplate::new(301).insert_header(
            "Location",
            format!("http://localhost:{port}/m.json").as_str(),
        ))
        .mount(&server)
        .await;
    Mock::given(path("/loop.json"))
        .respond_with(ResponseTemplate::new(307).insert_header("Location", "/loop.json"))
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let languages = ["en".to_string()];
    let read = library
        .read(&format!("{}/old.json", server.uri()), &languages)
        .await
        .unwrap();
    assert!(matches!(read, LibraryRead::Collection(_)));
    assert_eq!(
        library
            .read(&format!("{}/inside.json", server.uri()), &languages)
            .await
            .err(),
        Some(IiifError::AddressLocal)
    );
    assert!(matches!(
        library
            .read(&format!("{}/loop.json", server.uri()), &languages)
            .await,
        Err(IiifError::Unreachable(_))
    ));
}

#[test]
fn retry_after_reads_seconds_and_dates() {
    assert_eq!(retry_after("120"), Some(120));
    assert_eq!(retry_after(" 0 "), Some(0));
    assert_eq!(
        http_date("Sun, 06 Nov 1994 08:49:37 GMT"),
        Some(784_111_777)
    );
    assert_eq!(retry_after("Sun, 06 Nov 1994 08:49:37 GMT"), Some(0));
    assert_eq!(retry_after("soon"), None);
}

fn fetched(bytes: &[u8], content_type: Option<&str>) -> Fetched {
    Fetched {
        bytes: bytes.to_vec(),
        content_type: content_type.map(str::to_string),
    }
}

#[test]
fn a_thumbnail_is_known_by_its_first_bytes() {
    let kind = |bytes: &[u8]| fetched(bytes, Some("text/html")).image_mime();
    assert_eq!(kind(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
    assert_eq!(kind(b"\x89PNG\r\n"), Some("image/png"));
    assert_eq!(kind(b"RIFF\0\0\0\0WEBP"), Some("image/webp"));
    assert_eq!(kind(b"GIF89a"), Some("image/gif"));
    // A TIFF is kept as a page, but a window cannot show it.
    assert_eq!(kind(b"II*\0"), None);
    assert_eq!(kind(b"RIFF\0\0\0\0WAVE"), None);
    assert_eq!(kind(b""), None);
}

#[test]
fn a_thumbnail_that_is_no_picture_is_refused_with_what_the_server_said() {
    let (mime, bytes) = fetched(b"GIF89a", None).into_image().unwrap();
    assert_eq!(
        (mime, bytes.as_slice()),
        ("image/gif", b"GIF89a".as_slice())
    );
    let refused = fetched(b"<html>", Some("text/html")).into_image();
    assert!(matches!(refused, Err(IiifError::NotAnImage(kind)) if kind == "text/html"));
    let unsaid = fetched(b"<html>", None).into_image();
    assert!(matches!(unsaid, Err(IiifError::NotAnImage(kind)) if kind.is_empty()));
}
