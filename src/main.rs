// Hide the extra console window on Windows release builds (no effect on Linux).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::webview::{NewWindowResponse, PermissionKind, PermissionResponse};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const START_URL: &str = "https://claude.ai/messages";

/// Hosts that stay inside the app window. Everything else opens in the default browser.
/// Sign-in providers are included so logging in works inside the window.
fn is_in_app_host(host: &str) -> bool {
    // hcaptcha.com: claude.ai's "verify your browser" check runs in iframes from there.
    const SUFFIXES: &[&str] = &[
        "claude.ai",
        "anthropic.com",
        "claudeusercontent.com",
        "hcaptcha.com",
    ];
    const EXACT: &[&str] = &["accounts.google.com", "appleid.apple.com"];
    EXACT.contains(&host)
        || SUFFIXES
            .iter()
            .any(|s| host == *s || host.ends_with(&format!(".{s}")))
}

fn stays_in_app(url: &Url) -> bool {
    match url.scheme() {
        // Internal page plumbing (iframes, downloads-in-page, blank popups).
        "about" | "data" | "blob" => true,
        "https" => url.host_str().is_some_and(is_in_app_host),
        _ => false,
    }
}

fn open_externally(app: &AppHandle, url: &Url) {
    eprintln!("claude-duet: kept out of window: {url}");
    // Only hand ordinary web links and mail links to the desktop.
    if matches!(url.scheme(), "http" | "https" | "mailto") {
        if let Err(e) = app.opener().open_url(url.as_str(), None::<&str>) {
            eprintln!("claude-duet: could not open {url} in the browser: {e}");
        }
    }
}

fn main() {
    tauri::Builder::default()
        // Launching a second time just focuses the existing window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let nav_handle = app.handle().clone();
            let popup_handle = app.handle().clone();

            WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(START_URL.parse().expect("valid start URL")),
            )
            .title("Claude Duet")
            .inner_size(1100.0, 800.0)
            .min_inner_size(420.0, 500.0)
            .center()
            // Let claude.ai show desktop notifications; other permissions keep WebKit's default.
            .on_permission_request(|_, kind| match kind {
                PermissionKind::Notifications => PermissionResponse::Allow,
                _ => PermissionResponse::Default,
            })
            // Link clicks / redirects in the main window.
            .on_navigation(move |url| {
                if stays_in_app(url) {
                    true
                } else {
                    open_externally(&nav_handle, url);
                    false
                }
            })
            // target="_blank" links and window.open().
            .on_new_window(move |url, _features| {
                if stays_in_app(&url) {
                    NewWindowResponse::Allow
                } else {
                    open_externally(&popup_handle, &url);
                    NewWindowResponse::Deny
                }
            })
            .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Claude Duet");
}
