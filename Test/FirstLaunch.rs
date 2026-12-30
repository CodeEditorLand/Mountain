//! # LibraryMountain::Test::FirstLaunch: packaged-app first-launch smoke
//!
//! ## Contract
//!
//! - `First_Launch_Opens_Index`: when a built Mountain binary exists (env
//!   `MOUNTAIN_APP_BINARY`, else `Land/Target/debug/bundle/macos/Mountain.app/
//!   Contents/MacOS/Mountain`, else `Element/Mountain/Target/debug/bundle/
//!   macos/Mountain.app/Contents/MacOS/Mountain`), spawns it with `LandRoute`
//!   and `LandProfile` removed and `MountainSingleInstance=Off`, waits up to 12
//!   s for the localhost listener, kills it and asserts: the process stayed
//!   alive until the check, the captured output has no `asset not found`,
//!   `panicked` or `[ERROR]` lines, and the log is non-empty. Passes without a
//!   bundle (CI without a built app).
//! - `MUST` kill the spawned process before returning (mechanism: `Child::kill`
//!   + `Child::wait`).
//!
//! ## Limits
//!
//! - One `web content process terminated` line is expected and benign:
//!   `tauri-runtime-wry` logs that string while installing its default
//!   web-content-process-terminate handler at webview build time, and the
//!   handler reloads the webview if a process actually dies. The test asserts
//!   at most one occurrence (more means a webview was recreated or a real
//!   termination happened).
//! - Only checks the first 12 s of stdout/stderr, not the OS log file, and does
//!   not drive the UI.
//! - Replaces the former `Test/FirstLaunch.sh` script, which the repository
//!   ShellAllowlist gate disallows (`Run.sh`/`prepublishOnly.sh` only).

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "FirstLaunch/Launch.rs"]
pub mod Launch;

#[path = "FirstLaunch/Support.rs"]
mod Support;
