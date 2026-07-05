# Desktop Notifications — Design

**Date:** 2026-07-05
**Status:** Approved design, ready for implementation planning
**Scope:** Deliver web-app notifications to the Linux desktop, with a per-app Allow/Silence control.

## Problem

Web apps hosted in WebApps cannot currently raise desktop notifications. WebKitGTK
denies the Web Notifications permission by default, and the app's WebKit
`permission-request` handler (`src-tauri/src/commands/webviews.rs`) only handles
`UserMediaPermissionRequest` — every other request type falls through to WebKit's
default policy, which denies notifications. So a page's `Notification.requestPermission()`
resolves to `denied` and `new Notification(...)` never surfaces anything.

We want two things:

1. **Show notifications** raised by a web app (`new Notification(...)`) on the user's
   desktop.
2. **A per-app Silence/Allow control** so the user can mute a noisy app.

## Decisions (from brainstorming)

- **Control model:** Binary **Allowed / Silenced** per app. No browser-style permission
  prompt — the site's `Notification.requestPermission()` is auto-granted so the web app's
  code runs normally; gating happens at *display* time, not permission time. This means
  toggling Silence takes effect immediately without the page re-requesting anything.
- **Default:** New (and pre-existing) apps default to **Allowed**.
- **Toggle UI:** A **bell icon in the TopBar**, next to the camera/mic permission icons,
  reflecting and toggling the active app's state. (No context-menu item.)
- **On click:** Clicking a desktop notification **raises the WebApps window and switches
  to the app that sent it**. This requires us to intercept notifications and re-display
  them from Rust, which also gives them a consistent icon (the app's favicon) and app name.
- **Platform:** Linux/WebKitGTK only, consistent with the existing media-permission
  feature. Non-Linux builds get no-op stubs.

## Architecture

Three layers, mirroring the existing media-permission feature:

```
┌─────────────────────────────────────────────────────────────────┐
│ Web page: new Notification("New message", {...})                  │
└───────────────┬───────────────────────────────────────────────────┘
                │ WebKitGTK signals
                ▼
┌─────────────────────────────────────────────────────────────────┐
│ webviews.rs (Linux, per app-webview):                             │
│  • connect_permission_request → NotificationPermissionRequest      │
│      → always .allow()  (auto-grant; gate happens at display)      │
│  • connect_show_notification → WebKitNotification                  │
│      → look up app's notifications setting in AppState.spaces       │
│         · Silenced → return true (suppress; nothing shown)          │
│         · Allowed  → build & show a desktop notification            │
│                      (notify-rust), return true (we handled it)     │
└───────────────┬───────────────────────────────────────────────────┘
                │ user clicks the desktop notification
                ▼
┌─────────────────────────────────────────────────────────────────┐
│ Click handler (background thread from notify-rust):               │
│  app_handle.run_on_main_thread(||):                                │
│   • raise + focus the "main" window                                │
│   • emit "notification-activated" { space_id, app_id }             │
│      → frontend switches space (if needed) + opens/switches app     │
└─────────────────────────────────────────────────────────────────┘
```

### Config model — `src-tauri/src/config/models.rs`

Add a binary setting to the existing `AppPermissions` struct (which already holds
`camera` and `microphone`):

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum NotificationSetting {
    #[default]
    Allowed,
    Silenced,
}

// in AppPermissions:
#[serde(default)]
pub notifications: NotificationSetting,
```

- `#[default] Allowed` + `#[serde(default)]` means configs written before this field
  existed deserialize to `Allowed` — matching the "default Allowed" decision and requiring
  no migration.
- Serializes as `notifications = "allowed"` / `"silenced"` in the space TOML.

### Backend command — `src-tauri/src/commands/permissions.rs`

Add one command (registered in `lib.rs`'s `invoke_handler`):

```rust
#[tauri::command]
pub fn set_app_notifications(
    app_handle, space_id, app_id,
    setting: NotificationSetting,
    state,
) -> Result<AppPermissions, String>
```

It mutates `app.permissions.notifications`, persists via `storage::save_space`, emits
`notification-setting-changed { app_id, permissions }`, and returns the updated
`AppPermissions`. `get_app_permissions` already returns the whole `AppPermissions`, so it
now carries the notifications field for free — no new getter needed.

Because display is gated live at the `show-notification` signal by reading current state,
a Silence toggle takes effect on the very next notification with no reload.

### WebKit signal wiring — `src-tauri/src/commands/webviews.rs`

Inside the existing `#[cfg(target_os = "linux")]` `with_webview` block in
`ensure_app_open` (where media permission + capture signals are already connected):

1. **Permission grant.** In the existing `connect_permission_request` closure, before the
   media downcast, try to downcast to `webkit2gtk::NotificationPermissionRequest`; if it
   matches, call `request.allow()` and return `true`. (Auto-grant so the page's JS works;
   Silencing is enforced at display.)

2. **Display.** Connect `connect_show_notification(move |_wv, notification| { ... })`:
   - Read `notification.title()` and `notification.body()`.
   - Look up the app in `AppState.spaces` by the captured `app_id` to get its current
     `notifications` setting, its `name`, and its `icon` (local favicon path).
   - If `Silenced`: return `true` (handled → WebKit shows nothing).
   - If `Allowed`: build a `notify-rust::Notification` with summary = title, body = body,
     `appname` = app name, `icon` = the favicon path if it's a real file (else a bundled
     default), add a default action, `show()` it, and spawn a short-lived thread that
     `wait_for_action`s; on the click/default action, call `run_on_main_thread` to raise
     the window and emit `notification-activated`. Return `true`.

   Returning `true` tells WebKit we handled display, so it does not also show its own.

3. **Click → focus + switch.** The `run_on_main_thread` closure:
   - `get_window("main")` → `.unminimize()`, `.show()`, `.set_focus()`.
   - `emit("notification-activated", { space_id, app_id })`.

   We resolve `space_id` for the app from `AppState.spaces` at notification-build time and
   capture it into the click closure, so the frontend can switch spaces if the app lives in
   a non-active space.

### Dependency

Add `notify-rust` to the Linux-only `[target.'cfg(...linux...)']` dependencies in
`Cargo.toml` (it wraps the `org.freedesktop.Notifications` DBus interface and supports
per-notification actions/click callbacks). We use it directly rather than
`tauri-plugin-notification` because we need reliable click-action handling and control over
the app identity/icon, and because this path is already Linux-scoped like the rest of the
WebKit integration.

### Frontend

- **`src/lib/types/index.ts`** — add `notifications: "allowed" | "silenced"` to the
  `AppPermissions` interface.
- **`src/lib/api.ts`** — add `setAppNotifications(spaceId, appId, setting)` wrapper for the
  new command.
- **`src/lib/components/PermissionIcons.svelte`** — add a **bell icon**. Unlike the
  camera/mic icons (which hide in the `ask` state), the bell is **always shown** whenever
  there is a current app: a normal bell when `Allowed`, a slashed bell when `Silenced`.
  Clicking calls `setAppNotifications(...)` to toggle. It reuses the component's existing
  `currentApp` derivation and already-present `loadSpaces()` refresh on
  permission-change events (extend the existing listener, or add one for
  `notification-setting-changed`).
- **`src/App.svelte`** (sidebar mode) — add a listener for `notification-activated`
  `{ space_id, app_id }` that switches to `space_id` if it isn't active (existing
  `switchSpace` store action) and then opens/switches to the app (existing `openApp`
  store action). This reuses the same flow the sidebar already uses to open apps.

## Error handling

- Notification build/show failures (no DBus daemon, bad icon path) are logged and swallowed
  — a failed notification must never crash the web process or the app.
- If the app can't be found in state at display time (e.g. removed mid-flight), suppress
  (return `true`) and log.
- The click thread exits after one action-or-close; if the daemon never reports, the thread
  ends when the notification closes. No unbounded thread growth in practice (one per shown
  notification, short-lived).
- Missing/`"auto"` favicon path → fall back to a bundled default icon rather than passing a
  non-existent path.

## Testing

- **Rust unit tests (`models.rs`):**
  - A space TOML without a `notifications` key deserializes to `NotificationSetting::Allowed`
    (default-on-missing).
  - Round-trip: `Silenced` serializes to `"silenced"` and back.
  - Setting `notifications` does not disturb `camera`/`microphone` (mirrors the existing
    "mutating camera doesn't touch microphone" test).
- **Rust unit test (`permissions.rs`):** `set_app_notifications` updates the target app's
  setting and leaves other apps untouched.
- **Manual / integration (Linux):**
  - A test page calling `new Notification("hi", { body: "there" })` shows a desktop
    notification when the app is Allowed.
  - Toggling the TopBar bell to Silenced suppresses the next notification with no reload;
    toggling back restores it.
  - Clicking a shown notification raises the WebApps window and switches to the sending app,
    including when that app is in a non-active space.
  - Setting survives restart (persisted in the space TOML).

## Out of scope (YAGNI)

- Routing the click back into the web page's `notification.onclick` (e.g. opening the exact
  email/message). v1 focuses the app; deep-linking into page state is a future enhancement.
- Push API / background (service-worker) notifications — service workers are deliberately
  disabled in this app. Only foreground `new Notification(...)` is covered.
- A tri-state Ask/Allow/Block model or a global (all-apps) notification kill switch.
- Non-Linux platforms (stubbed, consistent with media permissions).
```
