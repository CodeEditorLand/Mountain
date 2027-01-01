//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::Matches: window method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for the `Window.` prefix, the window
//!   helpers `setStatusBarMessage`, `createStatusBarItem` and
//!   `createOutputChannel`, the bare MainThread `getInitialState`/`openUri`
//!   aliases, the `output.create`/`output.replace`/`output.show`/
//!   `output.dispose` output-service methods and the `MainThreadQuickOpenShape`
//!   methods (`createOrUpdate`, `input`, `setError`, `setItems`,
//!   `MainThreadQuickOpenShape.show`/`.dispose`).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a window method.
pub fn Fn(MethodName:&str) -> bool {

	// Matches every Window.* method; only the arms in CreateEffect handle it.
	crate::EffectClaims::Matches("WindowUI", MethodName)
}
