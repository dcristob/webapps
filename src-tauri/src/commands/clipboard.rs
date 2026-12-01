//! Native clipboard read for app webviews.
//!
//! WebKitGTK's async Clipboard API (`navigator.clipboard.read()` / `readText()`)
//! returns empty items (or `NotAllowedError`) for content copied from other
//! applications. Apps that paste from their own menus instead of a native paste
//! event — e.g. Outlook on the web's right-click "Paste" — therefore get nothing.
//! The injected JS (see `webviews::CLIPBOARD_FIX_JS`) falls back to this command,
//! which reads the system clipboard through GTK.
//!
//! Security: this hands the system clipboard to page JavaScript, which can call
//! the IPC command directly. Browsers gate clipboard reads on a user gesture; we
//! enforce the equivalent here in Rust (where pages can't forge it) by only
//! serving reads shortly after a real GTK button/key press in an app webview.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Webview};

/// How long after a real user input a clipboard read is allowed.
const USER_INPUT_WINDOW_MS: u64 = 2000;

static LAST_USER_INPUT_MS: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Record a genuine user input (GTK button/key press) in an app webview.
pub fn note_user_input() {
    LAST_USER_INPUT_MS.store(now_ms(), Ordering::Relaxed);
}

fn input_is_recent(last_ms: u64, now_ms: u64) -> bool {
    last_ms != 0 && now_ms >= last_ms && now_ms - last_ms <= USER_INPUT_WINDOW_MS
}

/// Decode clipboard HTML. Most apps offer UTF-8, but Firefox/Chromium-based
/// apps may offer `text/html` as UTF-16LE (usually with a BOM).
fn decode_html(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let is_utf16 = bytes.starts_with(&[0xFF, 0xFE])
        || (bytes.len() >= 2 && bytes.len() % 2 == 0 && bytes[1] == 0 && bytes[0] != 0);
    let s = if is_utf16 {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
            .trim_start_matches('\u{FEFF}')
            .to_string()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    let s = s.trim_end_matches('\0').to_string();
    (!s.is_empty()).then_some(s)
}

#[derive(Debug, Default, Serialize)]
pub struct ClipboardContents {
    pub text: Option<String>,
    pub html: Option<String>,
}

#[tauri::command]
pub async fn read_system_clipboard(
    app_handle: AppHandle,
    webview: Webview,
) -> Result<ClipboardContents, String> {
    if !webview.label().starts_with("app-") {
        return Err("Clipboard read not allowed from this webview".into());
    }
    if !input_is_recent(LAST_USER_INPUT_MS.load(Ordering::Relaxed), now_ms()) {
        return Err("Clipboard read requires a recent user gesture".into());
    }
    read_native(app_handle).await
}

#[cfg(target_os = "linux")]
async fn read_native(app_handle: AppHandle) -> Result<ClipboardContents, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    // GTK clipboard access must happen on the main thread.
    app_handle
        .run_on_main_thread(move || {
            let cb = gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD);
            let text = cb.wait_for_text().map(|s| s.to_string()).filter(|s| !s.is_empty());
            let html = cb
                .wait_for_contents(&gtk::gdk::Atom::intern("text/html"))
                .and_then(|d| decode_html(&d.data()));
            let _ = tx.send(ClipboardContents { text, html });
        })
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(3)))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Clipboard read timed out: {e}"))
}

#[cfg(not(target_os = "linux"))]
async fn read_native(_app_handle: AppHandle) -> Result<ClipboardContents, String> {
    Err("Native clipboard fallback is only needed on Linux".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_allowed_only_shortly_after_input() {
        assert!(!input_is_recent(0, 10_000), "no input ever recorded");
        assert!(input_is_recent(10_000, 10_000));
        assert!(input_is_recent(10_000, 10_000 + USER_INPUT_WINDOW_MS));
        assert!(!input_is_recent(10_000, 10_001 + USER_INPUT_WINDOW_MS));
        assert!(!input_is_recent(10_000, 9_000), "clock went backwards");
    }

    #[test]
    fn decodes_utf8_html() {
        assert_eq!(decode_html(b"<b>hi</b>").as_deref(), Some("<b>hi</b>"));
        assert_eq!(decode_html(b""), None);
    }

    #[test]
    fn decodes_utf16le_html_with_and_without_bom() {
        let enc = |s: &str, bom: bool| {
            let mut v: Vec<u8> = if bom { vec![0xFF, 0xFE] } else { vec![] };
            v.extend(s.encode_utf16().flat_map(|u| u.to_le_bytes()));
            v
        };
        assert_eq!(decode_html(&enc("<i>é</i>", true)).as_deref(), Some("<i>é</i>"));
        assert_eq!(decode_html(&enc("<i>x</i>", false)).as_deref(), Some("<i>x</i>"));
    }
}
