//! # LibraryMountain::Binary::Main::AppLifecycle::Close: CloseRequested intercept
//!
//! ## Contract
//!
//! - `Fn(MainWindow)`: when a window exists, installs one `on_window_event`
//!   handler on it. When `Gate::IsLandDisabled()` is false, intercepts
//!   `WindowEvent::CloseRequested`, prevents the close, and emits
//!   `sky://window/close-requested` to the webview so Cmd+W routes through the
//!   workbench instead of killing the window. On `WindowEvent::Destroyed`
//!   (the final teardown, after Sky calls `nativeHost:closeWindow` or after a
//!   native close under `Disable=true`) it releases every extension lock and
//!   waiter owned by the closing window through
//!   `IPC::WindServiceHandlers::ExtensionLock::Acquire::Release_Window`.
//! - `MUST` release extension locks only on `Destroyed`, never on the
//!   intercepted `CloseRequested`: Cmd+W may close an editor tab while the
//!   window stays open, so releasing there would drop locks the still-open
//!   window needs.
//! - `MUST` release for both window identifiers the workbench may have sent to
//!   `extensionLock:acquire`: the numeric sandbox `windowId` (`1`, from
//!   `ResolveConfiguration` / `nativeHost:getActiveWindowId`) and the Tauri
//!   window label / `INativeWindowConfiguration.windowId` (`main`).
//! - `WindowEvent::Focused(Focused)`: records the main-window focus in
//!   `WorkspaceState::SetWindowFocused` (`IsFocused`, with `IsActive` derived
//!   from it), then sends the ext host the base64 bytes of the Windows `HWND`
//!   (the same bytes `Window::Provider::Trait::GetNativeHandle` returns;
//!   `null` on blur/non-Windows, so the ext host's handle becomes
//!   `undefined`) through
//!   `ExtHostWindow$onDidChangeActiveNativeWindowHandle`, plus
//!   `ExtHostWindow$onDidChangeWindowFocus` / `$onDidChangeWindowActive` with
//!   the new boolean when the corresponding flag changed. State machine:
//!   Focused -> Active/Inactive -> Notified. This mirrors
//!   `mainThreadWindow.ts`'s `onDidChangeFocus`/`onDidChangeIsActive` wiring.
//! - On install, seeds the workspace window state from
//!   `WebviewWindow::is_focused()` so `$getInitialState` reads the live state
//!   even when the initial `Focused` event arrived before the handler existed.
//! - `Disable=true` skips the intercept and logs it (Cmd+W closes natively),
//!   but the `Destroyed` cleanup handler is still installed.
//!
//! ## Limits
//!
//! - Does not build the window or handle the webview's close reply; Sky calls
//!   `nativeHost:closeWindow` for the final teardown.
//! - Does not release extension locks on process exit (`Shutdown::Exit`):
//!   the lock table is in-process memory and disappears with the process.
//! - `Implementation detail:` `ReleaseExtensionLocks` serves the `Destroyed`
//!   arm only.
//! - The native window handle is Windows-only; macOS/Linux send `null` on both
//!   focus and blur. A disconnected Cocoon drops the notification silently and
//!   there is no startup send: the ext host learns the handle on the first
//!   focus event after it connects.
//! - Focus/active notifications are only sent when the flag changed; a
//!   disconnected Cocoon drops them silently and the ext host reads the
//!   current state from `$getInitialState` when it connects.
//! - Only the main window's `Focused` event is tracked; Tauri exposes no
//!   separate occlusion/minimize event here, so `active` mirrors `focused`.
//!
//! Because: on macOS Tauri maps Cmd+W to NSWindow's `performClose:` and the
//! menu wins the responder chain, so the webview never sees the keydown.

use crate::dev_log;
use super::Gate;

/// Base64-encoded native window handle bytes for `Window`, when available.
fn EncodedNativeHandle(Window:&tauri::WebviewWindow<tauri::Wry>) -> Option<String> {
	#[cfg(target_os = "windows")]
	{
		use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

		let Handle = Window.hwnd().ok()?;

		let Raw = Handle.0 as isize;

		Some(B64.encode(Raw.to_ne_bytes()))
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = Window;

		None
	}
}

/// Releases every extension lock and waiter owned by the closing window.
///
/// The workbench's main-process proxy identifies a window by the numeric
/// `windowId` from `ISandboxConfiguration` (`ResolveConfiguration` uses `1`,
/// `nativeHost:getActiveWindowId` answers `1`), while Mountain's initialization
/// data publishes the Tauri window label (`main`). Releasing the actual label,
/// `main` and `1` covers both shapes and is a cheap no-op for identifiers the
/// lock table never saw.
fn ReleaseExtensionLocks(Window:&tauri::WebviewWindow<tauri::Wry>) {
	let Label = Window.label().to_string();

	let mut Released:Vec<String> = Vec::new();

	for ID in [Label.as_str(), "main", "1"] {
		if Released.iter().any(|Each| Each.as_str() == ID) {
			continue;
		}

		Released.push(ID.to_string());

		crate::IPC::WindServiceHandlers::ExtensionLock::Acquire::Release_Window(
			ID,
		);
	}

	dev_log!(
		"window",
		"[UI] [Window] Released extension locks for window '{}'",
		Label
	);
}

/// Installs the CloseRequested intercept and Destroyed lock cleanup on the
/// main window when it exists.
pub fn Fn(MainWindow:Option<&tauri::WebviewWindow<tauri::Wry>>) {
	// -------------------------------------------------------------------------
	// [UI] [Window] Intercept CloseRequested so Cmd+W (and the macOS app
	// menu's Window > Close item) routes through the workbench instead of
	// killing the whole window.
	//
	// On macOS, Tauri 2.x installs a default app menu that maps Cmd+W to
	// NSWindow's `performClose:`. The webview's keydown handler never gets
	// the event because the menu wins the responder chain. The result the
	// user sees: hitting Cmd+W to close a tab nukes the entire editor.
	//
	// The fix is the standard Electron-style handshake:
	//   1. Mountain prevents the close.
	//   2. Mountain emits `sky://window/close-requested` to the webview.
	//   3. Sky listens, asks the workbench to close the active editor; if there
	//      is no active editor (or the workbench refuses), Sky calls
	//      `nativeHost:closeWindow`, which uses `WebviewWindow::destroy()` to
	//      tear the window down without re-firing CloseRequested.
	//
	// The same handler also catches `Destroyed`, the only reliable point at
	// which the window is really gone, and releases the extension locks the
	// closed window still held (otherwise a closed window could block another
	// window's extension activation forever).
	if let Some(MainWindow) = MainWindow {
		use tauri::{Emitter, Manager};

		use crate::ApplicationState::State::ApplicationState::SharedApplicationState;

		// Seed the workspace window state from the live window before the
		// handler is installed: the initial `Focused` event can arrive before
		// Cocoon connects, and the ext host reads this state through
		// `$getInitialState` / `Window.GetInitialState`.
		if let Some(State) = MainWindow.try_state::<SharedApplicationState>() {
			let InitialFocused = MainWindow.is_focused().unwrap_or(false);

			State.inner().Workspace.SetWindowFocused(InitialFocused);

			dev_log!(
				"window",
				"[UI] [Window] Initial focus state: focused={} active={}",
				InitialFocused,
				InitialFocused
			);
		}

		let CloseEmitter = MainWindow.clone();

		let Intercept = !Gate::IsLandDisabled();

		if !Intercept {
			dev_log!(
				"window",
				"[UI] [Window] Disable=true: CloseRequested intercept SKIPPED \
				 (Cmd+W will close window natively)"
			);
		}

		MainWindow.on_window_event(move |Event| {
			match Event {
				tauri::WindowEvent::CloseRequested { api, .. } => {
					if Intercept {
						api.prevent_close();

						let _ = CloseEmitter
							.emit("sky://window/close-requested", ());

						dev_log!(
							"window",
							"[UI] [Window] CloseRequested intercepted; \
							 forwarded to webview"
						);
					}
				},

				tauri::WindowEvent::Destroyed => {
					ReleaseExtensionLocks(&CloseEmitter);
				},

				tauri::WindowEvent::Focused(Focused) => {
					let NowFocused = *Focused;

					let Handle = if NowFocused {
						EncodedNativeHandle(&CloseEmitter)
					} else {
						None
					};

					// Focused -> Active/Inactive: record the event in the
					// workspace window state and derive active from focus.
					let (FocusValue, ActiveValue, FocusChanged, ActiveChanged) =
						match CloseEmitter
							.try_state::<SharedApplicationState>()
						{
							Some(State) => {
								let Transition = State
									.inner()
									.Workspace
									.SetWindowFocused(NowFocused);

								(
									Transition.State.IsFocused,
									Transition.State.IsActive,
									Transition.FocusedChanged,
									Transition.ActiveChanged,
								)
							},

							None => (NowFocused, NowFocused, true, true),
						};

					// -> Notified: push focus/active (when they changed) and
					// the native handle to the ext host.
					tauri::async_runtime::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"ExtHostWindow$onDidChangeActiveNativeWindowHandle"
								.to_string(),

							serde_json::json!([Handle]),
						)
						.await;

						if FocusChanged {
							let _ = crate::Vine::Client::SendNotification::Fn(
								"cocoon-main".to_string(),

								"ExtHostWindow$onDidChangeWindowFocus"
									.to_string(),

								serde_json::json!([FocusValue]),
							)
							.await;
						}

						if ActiveChanged {
							let _ = crate::Vine::Client::SendNotification::Fn(
								"cocoon-main".to_string(),

								"ExtHostWindow$onDidChangeWindowActive"
									.to_string(),

								serde_json::json!([ActiveValue]),
							)
							.await;
						}
					});
				},

				_ => {},
			}
		});
	}
}
