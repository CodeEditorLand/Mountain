//! # LibraryMountain::Binary::Main::AppLifecycle::Close::Intercept: CloseRequested intercept
//!
//! ## Contract
//!
//! - `Fn(MainWindow)`: when a window exists, installs one on_window_event`n//!
//!   handler on it. When Gate::IsLandDisabled() is false, intercepts
//!   WindowEvent::CloseRequested, prevents the close, and emits
//!   sky://window/close-requested to the webview. On
//!   WindowEvent::Destroyed`n//!   it releases every extension lock and waiter
//!   owned by the closing window through ReleaseExtensionLocks::Fn. Focus
//!   events update workspace window state and notify the ext host.
//!
//! ## Limits
//!
//! - Does not build the window or handle the webview's close reply.

/// Installs the CloseRequested intercept and Destroyed lock cleanup on the
/// main window when it exists.
///
/// # Reactor mode
///
/// Under `ReactorWorkspaceState` the workspace focus writes are async while the
/// setup seed and the Tauri window-event callback are synchronous; both go
/// through `ApplyWindowFocused`, which runs the write on Tauri's async runtime
/// and waits for its typed transition so events stay ordered.
pub fn Fn(MainWindow: Option<&tauri::WebviewWindow<tauri::Wry>>) {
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
		// Seed the workspace window state from the live window before the
		// handler is installed: the initial `Focused` event can arrive before
		// Cocoon connects, and the ext host reads this state through
		// `$getInitialState` / `Window.GetInitialState`.
		if let Some(State) = MainWindow.try_state::<SharedApplicationState>() {
			let InitialFocused = MainWindow.is_focused().unwrap_or(false);

			#[cfg(not(feature = "ReactorWorkspaceState"))]
			State.inner().Workspace.SetWindowFocused(InitialFocused);

			#[cfg(feature = "ReactorWorkspaceState")]
			ApplyWindowFocused(State.inner(), InitialFocused);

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
					super::ReleaseExtensionLocks::Fn(&CloseEmitter);
				},

				tauri::WindowEvent::Focused(Focused) => {
					let NowFocused = *Focused;

					let Handle = if NowFocused {
						super::EncodedNativeHandle::Fn(&CloseEmitter)
					} else {
						None
					};

					// Focused -> Active/Inactive: record the event in the
					// workspace window state and derive active from focus.
					let (FocusValue, ActiveValue, FocusChanged, ActiveChanged) =
						match CloseEmitter.try_state::<SharedApplicationState>()
						{
							Some(State) => {
								#[cfg(not(feature = "ReactorWorkspaceState"))]
								let Transition = State
									.inner()
									.Workspace
									.SetWindowFocused(NowFocused);

								#[cfg(feature = "ReactorWorkspaceState")]
								let Transition = ApplyWindowFocused(
									State.inner(),
									NowFocused,
								);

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
					Hosted::Execution::Spawn::Tauri(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							let _ = Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"ExtHostWindow$onDidChangeActiveNativeWindowHandle"
								.to_string(),

							serde_json::json!([Handle]),
						)
						.await;

							if FocusChanged {
								let _ = Vine::Client::Dispatch::SendNotification::Fn(
								"cocoon-main".to_string(),

								"ExtHostWindow$onDidChangeWindowFocus"
									.to_string(),

								serde_json::json!([FocusValue]),
							)
							.await;
							}

							if ActiveChanged {
								let _ = Vine::Client::Dispatch::SendNotification::Fn(
								"cocoon-main".to_string(),

								"ExtHostWindow$onDidChangeWindowActive"
									.to_string(),

								serde_json::json!([ActiveValue]),
							)
							.await;
							}
						},
					);
				},

				_ => {},
			}
		});

		use tauri::{Emitter, Manager};

use crate::ApplicationState::State::ApplicationState::SharedApplicationState::ApplicationStateSharedApplicationState as SharedApplicationState;
	}
}

/// `ReactorWorkspaceState` mode: runs one focus write on Tauri's async runtime
/// and waits for the actor's typed transition, preserving event order for the
/// synchronous setup seed and window-event callback.
#[cfg(feature = "ReactorWorkspaceState")]
fn ApplyWindowFocused(
	State:&crate::ApplicationState::State::ApplicationState::SharedApplicationState::ApplicationStateSharedApplicationState,

	Focused:bool,
) -> crate::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition::WorkspaceStateWindowFocusTransition
{
	let (Sender, Receiver) = std::sync::mpsc::channel();

	let Workspace = State.Workspace.clone();

	Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let _ = Sender.send(Workspace.SetWindowFocused(Focused).await);
		},
	);

	Receiver.recv().unwrap_or_else(|_| {
		crate::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition::WorkspaceStateWindowFocusTransition {
			State:State.Workspace.GetWindowState(),

			FocusedChanged:false,

			ActiveChanged:false,
		}
	})
}

use crate::dev_log;
use super::super::super::Support::Gate;
