//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Test::TrustAndWindowParity: TrustAndWindowParity

#[test]
fn Fn() {

	let State = WorkspaceState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Trust toggles false -> true -> false, matching the default atomic
		// flag's observable behavior.
		assert!(!State.GetTrustStatus());

		State.SetTrustStatus(true).await;

		assert!(State.GetTrustStatus());

		State.SetTrustStatus(false).await;

		assert!(!State.GetTrustStatus());

		// Window state replacement keeps every field.
		let Custom = WindowStateDTO::New(false, true, true, -2.0)
			.expect("custom window state");

		State.SetWindowState(Custom).await;

		let Stored = State.GetWindowState();

		assert!(!Stored.IsFocused);

		assert!(Stored.IsActive);

		assert!(Stored.IsFullScreen);

		assert_eq!(Stored.ZoomLevel, -2.0);

		// Focus transition from focused=false, active=true to focused=true:
		// focus changes, active stays true, fullscreen and zoom are untouched.
		let First = State.SetWindowFocused(true).await;

		assert!(First.State.IsFocused);

		assert!(First.State.IsActive);

		assert!(First.FocusedChanged);

		assert!(!First.ActiveChanged);

		assert!(First.State.IsFullScreen);

		assert_eq!(First.State.ZoomLevel, -2.0);

		assert!(State.GetWindowState().IsFocused);

		assert!(State.GetWindowState().IsActive);

		// Repeating the same focus event is a no-op transition.
		let Repeated = State.SetWindowFocused(true).await;

		assert!(!Repeated.FocusedChanged);

		assert!(!Repeated.ActiveChanged);

		assert!(Repeated.State.IsFocused);

		assert!(Repeated.State.IsActive);

		// focused -> inactive transition: both derived flags change.
		let Blurred = State.SetWindowFocused(false).await;

		assert!(!Blurred.State.IsFocused);

		assert!(!Blurred.State.IsActive);

		assert!(Blurred.FocusedChanged);

		assert!(Blurred.ActiveChanged);

		assert!(Blurred.State.IsFullScreen);

		assert_eq!(Blurred.State.ZoomLevel, -2.0);

		// A whole-state write after a focus event is reflected by later
		// transitions.
		let Restored = WindowStateDTO::New(true, true, false, 0.0)
			.expect("restored window state");

		State.SetWindowState(Restored).await;

		let BlurAfterRestore = State.SetWindowFocused(false).await;

		assert!(BlurAfterRestore.FocusedChanged);

		assert!(BlurAfterRestore.ActiveChanged);

		assert!(!BlurAfterRestore.State.IsFullScreen);
	});
}

use crate::ApplicationState::{
	DTO::Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
	State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
};
