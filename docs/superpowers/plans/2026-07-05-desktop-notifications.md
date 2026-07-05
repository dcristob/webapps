# Desktop Notifications Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver web-app notifications to the Linux desktop, with a per-app Allowed/Silenced toggle in the TopBar and click-to-focus.

**Architecture:** Auto-grant the WebKit notification permission so a page's `new Notification(...)` runs, then gate at *display* time via WebKitGTK's `show-notification` signal. Allowed apps get a desktop notification rendered from Rust via `notify-rust`; clicking it raises the window and switches to the sending app. A binary setting on `AppPermissions` (default Allowed) is toggled by a bell icon beside the existing camera/mic icons.

**Tech Stack:** Rust + Tauri v2 (`webkit2gtk` 2.0, `notify-rust` 4), Svelte 5 + TypeScript.

## Global Constraints

- All WebKit/notification backend code is **Linux-only** (`#[cfg(target_os = "linux")]`), consistent with the existing media-permission feature. No non-Linux stub command is needed here because the only new command (`set_app_notifications`) is pure config I/O and works cross-platform; only the WebKit signal wiring is gated.
- **Rust:** `thiserror` for errors, Tauri commands return `Result<T, String>`, one file per domain under `src-tauri/src/commands/`. All builder setup / command registration in `lib.rs`, never `main.rs`.
- **Svelte:** Svelte 5 runes (`$state`, `$derived`, `$props`), `svelte/store` for shared state. Components in `src/lib/components/`.
- **Config:** TOML under `~/.config/webapps/`. New serde fields MUST use `#[serde(default)]` so pre-existing config files still parse.
- **Commits:** Conventional commits (`feat:`, `fix:`, etc.).
- **Notification default:** a newly added or pre-existing app defaults to **Allowed**.

---

### Task 1: Config model — `NotificationSetting`

**Files:**
- Modify: `src-tauri/src/config/models.rs`
- Test: `src-tauri/src/config/models.rs` (inline `#[cfg(test)] mod tests`)

**Interfaces:**
- Produces: `pub enum NotificationSetting { Allowed, Silenced }` (derives `Default` → `Allowed`; serde `rename_all = "lowercase"`). New field `AppPermissions.notifications: NotificationSetting`.

- [ ] **Step 1: Write the failing tests**

Add these two tests inside the existing `mod tests` in `src-tauri/src/config/models.rs`:

```rust
    #[test]
    fn app_config_defaults_notifications_to_allowed_when_missing() {
        // A config written before the notifications field existed must default
        // to Allowed (notifications on).
        let toml = r#"
id = "abc"
name = "Test"
url = "https://example.com"
icon = "auto"
isolation_override = false
"#;
        let app: AppConfig = toml::from_str(toml).expect("parse");
        assert_eq!(app.permissions.notifications, NotificationSetting::Allowed);
    }

    #[test]
    fn app_permissions_notifications_roundtrip() {
        let perms = AppPermissions {
            camera: PermissionState::Ask,
            microphone: PermissionState::Ask,
            notifications: NotificationSetting::Silenced,
        };
        let s = toml::to_string(&perms).expect("serialize");
        assert!(s.contains(r#"notifications = "silenced""#));
        let back: AppPermissions = toml::from_str(&s).expect("deserialize");
        assert_eq!(back.notifications, NotificationSetting::Silenced);
    }
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cd src-tauri && cargo test --lib config::models`
Expected: FAIL — `NotificationSetting` undefined / `AppPermissions` has no field `notifications`.

- [ ] **Step 3: Add the enum and field**

In `src-tauri/src/config/models.rs`, add the enum immediately after the `MediaKind` enum (around line 92):

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum NotificationSetting {
    #[default]
    Allowed,
    Silenced,
}
```

Then add the field to `AppPermissions` (after `microphone`):

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppPermissions {
    #[serde(default)]
    pub camera: PermissionState,
    #[serde(default)]
    pub microphone: PermissionState,
    #[serde(default)]
    pub notifications: NotificationSetting,
}
```

- [ ] **Step 4: Fix the existing roundtrip test literal**

The existing `app_config_roundtrip_with_permissions` test (around line 139) constructs `AppPermissions { camera, microphone }` and will no longer compile. Add the new field:

```rust
            permissions: AppPermissions {
                camera: PermissionState::Allow,
                microphone: PermissionState::Block,
                notifications: NotificationSetting::Allowed,
            },
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cd src-tauri && cargo test --lib config::models`
Expected: PASS (all `config::models` tests, including the two new ones).

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/config/models.rs
git commit -m "feat(config): add per-app NotificationSetting (default Allowed)"
```

---

### Task 2: Backend command — `set_app_notifications`

**Files:**
- Modify: `src-tauri/src/commands/permissions.rs`
- Modify: `src-tauri/src/lib.rs` (register command in `invoke_handler`)
- Test: `src-tauri/src/commands/permissions.rs` (inline tests)

**Interfaces:**
- Consumes: `NotificationSetting`, `AppPermissions` from Task 1; `storage::save_space`; `AppState.spaces`.
- Produces: Tauri command `set_app_notifications(space_id: String, app_id: String, setting: NotificationSetting) -> Result<AppPermissions, String>`; emits event `notification-setting-changed { app_id, permissions }`.

- [ ] **Step 1: Write the failing test**

Add to the `mod tests` in `src-tauri/src/commands/permissions.rs`. This tests the pure mutation logic (the command's DB effect) against the sample space helper already defined there:

```rust
    #[test]
    fn setting_notifications_silenced_leaves_media_untouched() {
        let mut space = sample_space();
        let app = space.apps.iter_mut().find(|a| a.id == "a1").unwrap();
        app.permissions.notifications = NotificationSetting::Silenced;
        assert_eq!(app.permissions.notifications, NotificationSetting::Silenced);
        // Media permissions must be unaffected.
        assert_eq!(app.permissions.camera, PermissionState::Ask);
        assert_eq!(app.permissions.microphone, PermissionState::Ask);
    }
```

Add `NotificationSetting` to the test module's imports (the `use crate::config::models::{...}` line inside `mod tests`, or rely on `use super::*;` — add `NotificationSetting` to the top-of-file `use crate::config::models::{...}` in Step 3).

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd src-tauri && cargo test --lib commands::permissions`
Expected: FAIL — `NotificationSetting` not in scope.

- [ ] **Step 3: Implement the command**

In `src-tauri/src/commands/permissions.rs`, extend the top import to include the new type:

```rust
use crate::config::models::{AppPermissions, MediaKind, NotificationSetting, PermissionState};
```

Add the command (place it after `set_app_permission`):

```rust
#[tauri::command]
pub fn set_app_notifications(
    app_handle: AppHandle,
    space_id: String,
    app_id: String,
    setting: NotificationSetting,
    state: State<'_, AppState>,
) -> Result<AppPermissions, String> {
    let mut spaces = state.spaces.lock().map_err(|e| e.to_string())?;
    let space = spaces
        .iter_mut()
        .find(|s| s.space.id == space_id)
        .ok_or_else(|| format!("Space '{}' not found", space_id))?;
    let app = space
        .apps
        .iter_mut()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("App '{}' not found", app_id))?;

    app.permissions.notifications = setting;
    let perms = app.permissions.clone();
    storage::save_space(space).map_err(|e| e.to_string())?;

    let _ = app_handle.emit(
        "notification-setting-changed",
        serde_json::json!({
            "app_id": app_id,
            "permissions": perms,
        }),
    );

    Ok(perms)
}
```

- [ ] **Step 4: Register the command**

In `src-tauri/src/lib.rs`, add to the `tauri::generate_handler![...]` list, next to the other `commands::permissions::*` entries (around line 397):

```rust
            commands::permissions::set_app_notifications,
```

- [ ] **Step 5: Run tests + build to verify**

Run: `cd src-tauri && cargo test --lib commands::permissions && cargo build`
Expected: PASS (new test) and a clean build (command registration compiles).

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/commands/permissions.rs src-tauri/src/lib.rs
git commit -m "feat(commands): add set_app_notifications command"
```

---

### Task 3: WebKit wiring — grant, display, click-to-focus (Linux)

**Files:**
- Modify: `src-tauri/Cargo.toml` (add `notify-rust` to the Linux target deps)
- Modify: `src-tauri/src/commands/webviews.rs`

**Interfaces:**
- Consumes: `NotificationSetting` (Task 1); `AppState`; existing `with_webview` block in `ensure_app_open`.
- Produces: desktop notifications for Allowed apps; emits event `notification-activated { space_id, app_id }` on click. No unit test (requires a GTK display + DBus notification daemon) — verified by build + manual run.

- [ ] **Step 1: Add the `notify-rust` dependency**

In `src-tauri/Cargo.toml`, add `notify-rust` to the existing Linux/BSD target dependency table (the `[target.'cfg(any(target_os = "linux", ...))'.dependencies]` block):

```toml
[target.'cfg(any(target_os = "linux", target_os = "dragonfly", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))'.dependencies]
gtk = { version = "0.18", features = ["v3_24"] }
webkit2gtk = "2.0"
notify-rust = "4"
```

- [ ] **Step 2: Add the notification helper function**

In `src-tauri/src/commands/webviews.rs`, add this free function near the other `#[cfg(target_os = "linux")]` helpers (e.g. after `update_capture_state`, around line 396). It reads the app's current setting from state, suppresses when Silenced, and otherwise shows a desktop notification on a short-lived thread whose click action raises the window and emits `notification-activated`:

```rust
/// Show a desktop notification for `app_id`, gated by the app's current
/// NotificationSetting. Silenced apps are suppressed. Allowed apps get a
/// notification whose click raises the main window and switches to the app.
#[cfg(target_os = "linux")]
fn show_desktop_notification(app_handle: &AppHandle, app_id: &str, title: &str, body: &str) {
    use crate::config::models::NotificationSetting;

    let state = app_handle.state::<AppState>();
    let (setting, app_name, icon, space_id) = {
        let spaces = match state.spaces.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let mut found = None;
        for s in spaces.iter() {
            if let Some(a) = s.apps.iter().find(|a| a.id == app_id) {
                found = Some((
                    a.permissions.notifications,
                    a.name.clone(),
                    a.icon.clone(),
                    s.space.id.clone(),
                ));
                break;
            }
        }
        match found {
            Some(f) => f,
            None => return, // app removed mid-flight: suppress
        }
    };

    if setting == NotificationSetting::Silenced {
        return;
    }

    let title = title.to_string();
    let body = body.to_string();
    let app_id = app_id.to_string();
    let app_handle = app_handle.clone();

    // notify-rust's show()/wait_for_action block on DBus; run off the GTK main thread.
    std::thread::spawn(move || {
        let mut builder = notify_rust::Notification::new();
        builder
            .summary(&title)
            .body(&body)
            .appname(&app_name)
            .action("default", "Open");
        // Use the app's favicon if it's a real local file.
        if icon.starts_with('/') && std::path::Path::new(&icon).exists() {
            builder.icon(&icon);
        }

        match builder.show() {
            Ok(handle) => {
                handle.wait_for_action(move |action| {
                    if action == "default" {
                        let ah = app_handle.clone();
                        let _ = app_handle.run_on_main_thread(move || {
                            if let Some(win) = ah.get_window("main") {
                                let _ = win.unminimize();
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                            let _ = ah.emit(
                                "notification-activated",
                                serde_json::json!({
                                    "space_id": space_id,
                                    "app_id": app_id,
                                }),
                            );
                        });
                    }
                });
            }
            Err(e) => eprintln!("failed to show notification for {app_id}: {e}"),
        }
    });
}
```

- [ ] **Step 3: Auto-grant the notification permission**

Still in `webviews.rs`, find the existing `wk_webview.connect_permission_request(move |_wv, request| { ... })` closure (around line 728). Insert a notification-permission branch at the top of the closure body, before the `UserMediaPermissionRequest` downcast:

```rust
                wk_webview.connect_permission_request(move |_wv, request| {
                    use webkit2gtk::glib::Cast;
                    use webkit2gtk::PermissionRequestExt;
                    // Web Notifications: always grant permission so the page's
                    // `new Notification(...)` runs. Silencing is enforced later,
                    // at display time (see connect_show_notification).
                    if request
                        .clone()
                        .downcast::<webkit2gtk::NotificationPermissionRequest>()
                        .is_ok()
                    {
                        request.allow();
                        return true;
                    }
                    if let Ok(media_req) = request.clone().downcast::<webkit2gtk::UserMediaPermissionRequest>() {
                        handle_media_permission_request(
                            &app_handle_inner,
                            &space_id_inner,
                            &app_id_inner,
                            media_req,
                        );
                        return true; // we handled it (possibly async)
                    }
                    false
                });
```

(Note: `use webkit2gtk::PermissionRequestExt;` is added inside the closure to bring `allow()` into scope; the `use webkit2gtk::glib::Cast;` line already exists — keep only one.)

- [ ] **Step 4: Connect the `show-notification` signal**

In the same `with_webview` block, after the existing `connect_microphone_capture_state_notify` block (around line 763, still inside the closure), add:

```rust
                // Web notifications: intercept display so we can gate on the
                // app's Allowed/Silenced setting and render via the desktop.
                let app_handle_notif = app_handle_for_perm.clone();
                let app_id_notif = app_id_for_perm.clone();
                wk_webview.connect_show_notification(move |_wv, notification| {
                    use webkit2gtk::NotificationExt;
                    let title = notification.title().map(|s| s.to_string()).unwrap_or_default();
                    let body = notification.body().map(|s| s.to_string()).unwrap_or_default();
                    show_desktop_notification(&app_handle_notif, &app_id_notif, &title, &body);
                    // Return true: we take ownership of display (whether we showed
                    // it or intentionally suppressed it), so WebKit shows nothing.
                    true
                });
```

- [ ] **Step 5: Build to verify it compiles**

Run: `cd src-tauri && cargo build`
Expected: clean build. If `run_on_main_thread`, `get_window`, `emit`, or `state` are flagged as unresolved, confirm `tauri::{Emitter, Manager}` is imported at the top of `webviews.rs` (it is, line 5) — these methods come from those traits.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/src/commands/webviews.rs
git commit -m "feat(notifications): grant + display web notifications via WebKitGTK signals"
```

---

### Task 4: Frontend — types, API wrapper, and the TopBar bell toggle

**Files:**
- Modify: `src/lib/types/index.ts`
- Modify: `src/lib/api.ts`
- Modify: `src/lib/components/PermissionIcons.svelte`

**Interfaces:**
- Consumes: `set_app_notifications` command (Task 2); `notification-setting-changed` event.
- Produces: `NotificationSetting` TS type; `setAppNotifications(spaceId, appId, setting)` api wrapper; a bell button in `PermissionIcons`.

- [ ] **Step 1: Extend the TS types**

In `src/lib/types/index.ts`, add the notification type and field:

```typescript
export type PermissionState = "ask" | "allow" | "block";
export type MediaKind = "camera" | "microphone";
export type NotificationSetting = "allowed" | "silenced";

export interface AppPermissions {
  camera: PermissionState;
  microphone: PermissionState;
  notifications: NotificationSetting;
}
```

- [ ] **Step 2: Add the API wrapper**

In `src/lib/api.ts`, add `NotificationSetting` to the type import on line 2:

```typescript
import type { SpaceConfig, AppConfig, AppPermissions, MediaKind, PermissionState, NotificationSetting } from "./types";
```

Then add, after `getAppPermissions` (around line 156):

```typescript
export async function setAppNotifications(
  spaceId: string,
  appId: string,
  setting: NotificationSetting,
): Promise<AppPermissions> {
  return invoke("set_app_notifications", { spaceId, appId, setting });
}
```

- [ ] **Step 3: Add the bell icon to PermissionIcons**

In `src/lib/components/PermissionIcons.svelte`:

Add `setAppNotifications` to the api import (line 6):

```typescript
  import { setAppPermission, setAppNotifications, webviewReload, evalInApp } from "../api";
```

Add a derived state near the other permission deriveds (after `micState`, ~line 47):

```typescript
  const notifState = $derived(currentApp?.app.permissions?.notifications ?? "allowed");
```

Add a toggle handler (after the `onClick` function, ~line 70):

```typescript
  async function toggleNotifications() {
    const app = currentApp;
    if (!app) return;
    const next = notifState === "silenced" ? "allowed" : "silenced";
    await setAppNotifications(app.spaceId, app.app.id, next);
    await loadSpaces();
  }
```

Add the bell button inside the `.permission-icons` div, after the microphone `{#if}` block (~line 115). Unlike camera/mic (which hide in the neutral state), the bell is **always shown** when there is a current app, so muting is always one click away:

```svelte
    <button
      class={notifState === "silenced" ? "icon slashed" : "icon allowed"}
      title={notifState === "silenced"
        ? "Notifications silenced. Click to allow."
        : "Notifications allowed. Click to silence."}
      onclick={toggleNotifications}
      aria-label="Notification setting"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
        <path d="M13.73 21a2 2 0 0 1-3.46 0" />
        {#if notifState === "silenced"}
          <line x1="3" y1="3" x2="23" y2="21" stroke="currentColor" stroke-width="2" />
        {/if}
      </svg>
    </button>
```

Note: the `.permission-icons` div is currently only rendered inside `{#if currentApp}`, so the always-visible bell still correctly disappears when no app is active. The `.icon.allowed` and `.icon.slashed` style classes already exist in the component.

- [ ] **Step 4: Typecheck and build**

Run: `npm run check && npm run build`
Expected: no TypeScript/Svelte errors; build succeeds.

- [ ] **Step 5: Commit**

```bash
git add src/lib/types/index.ts src/lib/api.ts src/lib/components/PermissionIcons.svelte
git commit -m "feat(ui): add TopBar bell toggle for per-app notifications"
```

---

### Task 5: Frontend — activate app on notification click

**Files:**
- Modify: `src/App.svelte`

**Interfaces:**
- Consumes: `notification-activated { space_id, app_id }` event (Task 3); `switchSpace` api, `activeSpaceId` store, `openExistingApp` store action.
- Produces: window-content switches to the sending app when its desktop notification is clicked (the OS window is already raised by the Rust side).

- [ ] **Step 1: Add imports**

In `src/App.svelte`, ensure these are imported (add what's missing to the existing import block near the top of the `<script>`):

```typescript
  import { get } from "svelte/store";
  import { activeSpaceId } from "./lib/stores/spaces";
  import { openExistingApp } from "./lib/stores/apps";
  import * as api from "./lib/api";
```

(If `activeSpaceId` / stores are already imported from these paths, just add the missing names rather than duplicating the import.)

- [ ] **Step 2: Declare the unlisten handle**

Next to the other `let unlisten* : UnlistenFn | null = null;` declarations (around line 83-87), add:

```typescript
  let unlistenNotifActivated: UnlistenFn | null = null;
```

- [ ] **Step 3: Register the listener**

Inside the `onMount` sidebar block (`if (!dialogMode && !mode)`), after the `unlistenCancelled` listener (~line 143), add:

```typescript
      unlistenNotifActivated = await listen<{ space_id: string; app_id: string }>(
        "notification-activated",
        async (event) => {
          const { space_id, app_id } = event.payload;
          // Switch to the app's space first if we're not already in it, so the
          // sidebar highlights the right app; then open/switch to the app.
          if (get(activeSpaceId) !== space_id) {
            await api.switchSpace(space_id);
            activeSpaceId.set(space_id);
          }
          await openExistingApp(space_id, app_id);
        },
      );
```

- [ ] **Step 4: Clean up the listener**

In `onDestroy` (~line 149-156), add:

```typescript
    unlistenNotifActivated?.();
```

- [ ] **Step 5: Typecheck and build**

Run: `npm run check && npm run build`
Expected: no errors; build succeeds.

- [ ] **Step 6: Commit**

```bash
git add src/App.svelte
git commit -m "feat(ui): focus + switch to app when its notification is clicked"
```

---

### Task 6: End-to-end manual verification (Linux)

**Files:** none (verification only).

This feature's core (WebKit signals, DBus notifications, window focus) can't be unit-tested; verify it against a running build. Requires a running desktop notification daemon (standard on GNOME/KDE/most WMs).

- [ ] **Step 1: Build and install the dev build**

Run: `npm run tauri dev`
(Or a full install via `./scripts/install.sh` if testing the packaged binary. Close any running instance first — two instances corrupt shared WebKit state.)

- [ ] **Step 2: Verify notifications show**

Add/open an app that emits notifications (e.g. a test page, or a real app like Gmail/WhatsApp Web logged in). Trigger a notification. For a quick synthetic test, open any app, open its DevTools console (or use a simple test page) and run:

```javascript
Notification.requestPermission().then(p => { console.log(p); new Notification("Test title", { body: "Test body" }); });
```

Expected: permission resolves to `"granted"`; a desktop notification "Test title / Test body" appears with the app's icon and name.

- [ ] **Step 3: Verify silence**

Click the TopBar bell so it shows the slashed state. Trigger another notification (re-run the snippet). Expected: no desktop notification appears, and no reload was needed. Click the bell again to un-silence; notifications reappear.

- [ ] **Step 4: Verify click-to-focus**

With the WebApps window minimized or in the background, trigger a notification for an app, then click the notification. Expected: the WebApps window is raised and focused, and the sidebar switches to the app that sent it — including when that app lives in a different space than the currently active one.

- [ ] **Step 5: Verify persistence**

Silence an app, fully quit WebApps, relaunch. Expected: the app is still silenced (the bell shows the slashed state and notifications stay suppressed). Confirm the space's TOML under `~/.config/webapps/` contains `notifications = "silenced"` for that app.

- [ ] **Step 6: Run the full Rust test suite**

Run: `cd src-tauri && cargo test`
Expected: all tests pass.

---

## Self-Review Notes

- **Spec coverage:** Auto-grant permission (Task 3, Step 3) · display gating by Allowed/Silenced (Task 3, Steps 2+4) · binary setting default Allowed (Task 1) · `set_app_notifications` command + event (Task 2) · TopBar always-visible bell (Task 4) · click → raise window + switch app, incl. cross-space (Task 3 Step 2 + Task 5) · Linux-only gating (Global Constraints, `#[cfg]` on all WebKit code) · favicon/app-name identity + fallback (Task 3 Step 2) · error swallowing on show failure (Task 3 Step 2, `eprintln` + early returns).
- **Out-of-scope items** (page `onclick` deep-linking, Push/service-worker notifications, tri-state, global kill switch, non-Linux) are intentionally not implemented, per the spec.
- **Type consistency:** `NotificationSetting` = `Allowed`/`Silenced` (Rust, lowercase serde) ↔ `"allowed"`/`"silenced"` (TS); command name `set_app_notifications` and param `setting` match between `api.ts` (Task 4) and the command (Task 2); event names `notification-setting-changed` (emit Task 2) and `notification-activated` (emit Task 3, listen Task 5) are consistent.
