//! A YouTube video's title, asked of YouTube's public oEmbed endpoint when a link is pasted for
//! a new job: it needs no key, sends only the link, and also says when a video is private or
//! gone. Unlisted videos answer like public ones, so Gemini may still refuse them.

use std::time::Duration;

use reqwest::Client;

/// YouTube's oEmbed endpoint.
const OEMBED: &str = "https://www.youtube.com/oembed";

/// How long YouTube is waited for: a title is a convenience, and the researcher is waiting.
const TIMEOUT: Duration = Duration::from_secs(8);

/// Why YouTube says a video cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoRefused {
    /// Private, or otherwise not shown to anyone signed out.
    Private,
    /// Removed, or never there.
    Missing,
}

/// The title of the video at `link`; `Ok(None)` when YouTube could not be asked or did not
/// say, the link then kept untitled.
pub async fn video_title(http: &Client, link: &str) -> Result<Option<String>, VideoRefused> {
    title_at(http, OEMBED, link).await
}

async fn title_at(
    http: &Client,
    endpoint: &str,
    link: &str,
) -> Result<Option<String>, VideoRefused> {
    let response = http
        .get(endpoint)
        .query(&[("format", "json"), ("url", link)])
        .timeout(TIMEOUT)
        .send()
        .await;
    let Ok(response) = response else {
        return Ok(None);
    };
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    oembed_title(status, &body)
}

/// What oEmbed's answer says about a video: its title, or why it cannot be read.
fn oembed_title(status: u16, body: &str) -> Result<Option<String>, VideoRefused> {
    match status {
        200 => Ok(serde_json::from_str::<serde_json::Value>(body)
            .ok()
            .and_then(|v| v.get("title")?.as_str().map(str::to_string))
            .filter(|t| !t.trim().is_empty())),
        401 | 403 => Err(VideoRefused::Private),
        400 | 404 => Err(VideoRefused::Missing),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    /// Straight to the stand-in on this computer, whatever proxy the machine names.
    fn client() -> Client {
        Client::builder().no_proxy().build().unwrap_or_default()
    }

    #[test]
    fn oembed_gives_the_title_or_says_why_a_video_cannot_be_read() {
        assert_eq!(
            oembed_title(
                200,
                r#"{"title":"Prêche du vendredi","author_name":"Mosquée"}"#
            ),
            Ok(Some("Prêche du vendredi".to_string()))
        );
        assert_eq!(
            oembed_title(401, "Unauthorized"),
            Err(VideoRefused::Private)
        );
        assert_eq!(oembed_title(404, "Not Found"), Err(VideoRefused::Missing));
        // YouTube busy or changed: the link is kept, untitled.
        assert_eq!(oembed_title(503, ""), Ok(None));
        assert_eq!(oembed_title(200, "not json"), Ok(None));
        assert_eq!(oembed_title(200, r#"{"title":"  "}"#), Ok(None));
    }

    #[tokio::test]
    async fn the_link_is_sent_whole_as_the_url_asked_about() {
        let server = MockServer::start().await;
        let link = "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42";
        Mock::given(method("GET"))
            .and(path("/oembed"))
            .and(query_param("format", "json"))
            .and(query_param("url", link))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"title":"Sermon"}"#))
            .expect(1)
            .mount(&server)
            .await;
        let endpoint = format!("{}/oembed", server.uri());
        let title = title_at(&client(), &endpoint, link).await;
        assert_eq!(title, Ok(Some("Sermon".to_string())));
    }

    #[tokio::test]
    async fn no_answer_keeps_the_link_untitled() {
        // Nothing listens there.
        let title = title_at(&client(), "http://127.0.0.1:9/oembed", "x").await;
        assert_eq!(title, Ok(None));
    }
}
