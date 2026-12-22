//! The test build's window driven where its webview has no driver of its own (WKWebView offers
//! neither WebDriver nor the DevTools protocol): scripts evaluated in the page and the window
//! sized, asked by the process that started the app, over the app's own standard input and output.
//! No port is opened, so nothing but that process can ask. `e2e-store/stage.ts` is the other end
//! (docs/decisions/2026-12-22-store-screenshots-by-command.md).
//!
//! Listening starts only when [`STAGE`] is set. Each request is one line of JSON, `{"id":1,
//! "eval":"<script>"}` or `{"id":2,"size":[1440,900]}` (`"size":null` only measures), and each
//! answer one line starting with [`ANSWER`], since the log is written to the same output. The app
//! ends when its input closes, so none outlives a driver that was stopped.

use std::io::BufRead;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

/// Set to any value, has the test build listen on its standard input.
pub const STAGE: &str = "KALAMU_TEST_STAGE";
/// What starts a line that answers a request.
const ANSWER: &str = "KALAMU-STAGE ";

#[derive(Deserialize)]
struct Request {
    id: u64,
    #[serde(flatten)]
    ask: Ask,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Ask {
    /// A script; its value comes back as the webview writes it in JSON.
    Eval(String),
    /// The window's size, title bar included, in points; none leaves it as it is.
    Size(Option<(f64, f64)>),
}

/// The window as it stands, and the room the screen leaves it (without the menu bar and the
/// Dock), in points; `scale` is how many pixels a point has.
#[derive(Serialize)]
struct Measured {
    size: (f64, f64),
    room: (f64, f64),
    scale: f64,
}

/// Answers the driver's requests until the app's input closes, when [`STAGE`] is set.
pub fn listen(app: &AppHandle) {
    if std::env::var_os(STAGE).is_none() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            match serde_json::from_str(&line) {
                Ok(request) => take(&app, request),
                Err(error) => tracing::warn!(%error, "test build: a request not understood"),
            }
        }
        app.exit(0);
    });
}

fn take(app: &AppHandle, Request { id, ask }: Request) {
    let Some(window) = app.get_webview_window("main") else {
        return answer(id, Err("the app has no window".into()));
    };
    match ask {
        Ask::Eval(script) => {
            // An empty value is a script the webview refused, whose reason it does not give.
            let evaluated = window.eval_with_callback(script, move |value| {
                answer(
                    id,
                    serde_json::from_str(&value).map_err(|_| "the script did not run".into()),
                );
            });
            if let Err(error) = evaluated {
                answer(id, Err(error.to_string()));
            }
        }
        Ask::Size(size) => answer(
            id,
            measure(&window, size)
                .map_err(|e| e.to_string())
                .and_then(|m| serde_json::to_value(m).map_err(|e| e.to_string())),
        ),
    }
}

/// Gives the window its size, in the top left of the room the screen has, in front of the others.
fn measure(window: &WebviewWindow, size: Option<(f64, f64)>) -> tauri::Result<Measured> {
    let scale = window.scale_factor()?;
    let room = window
        .current_monitor()?
        .map(|screen| *screen.work_area())
        .unwrap_or_default();
    if let Some((width, height)) = size {
        let title_bar = window.outer_size()?.height - window.inner_size()?.height;
        let pixels = PhysicalSize::new(width * scale, height * scale).cast::<u32>();
        window.set_size(PhysicalSize::new(
            pixels.width,
            pixels.height.saturating_sub(title_bar),
        ))?;
        window.set_position(PhysicalPosition::new(room.position.x, room.position.y))?;
        window.show()?;
        window.set_focus()?;
    }
    let points = |size: PhysicalSize<u32>| {
        let size = size.to_logical::<f64>(scale);
        (size.width, size.height)
    };
    Ok(Measured {
        size: points(window.outer_size()?),
        room: points(room.size),
        scale,
    })
}

fn answer(id: u64, result: Result<serde_json::Value, String>) {
    let line = match result {
        Ok(ok) => serde_json::json!({ "id": id, "ok": ok }),
        Err(error) => serde_json::json!({ "id": id, "error": error }),
    };
    println!("{ANSWER}{line}");
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_read_as_the_driver_writes_it() {
        let read = |line: &str| serde_json::from_str::<Request>(line).unwrap();
        let eval = read(r#"{"id":1,"eval":"1 + 1"}"#);
        assert!(matches!(eval, Request { id: 1, ask: Ask::Eval(s) } if s == "1 + 1"));
        let size = read(r#"{"id":2,"size":[1440,900]}"#);
        assert!(matches!(size.ask, Ask::Size(Some((w, h))) if w == 1440.0 && h == 900.0));
        assert!(matches!(
            read(r#"{"id":3,"size":null}"#).ask,
            Ask::Size(None)
        ));
    }
}
