//! # LibraryMountain::Shim::NativeBus::Handle: route swallowed methods
//!
//! ## Contract
//!
//! - `Fn(&AppHandle, &str, &[Value]) -> Result<Value, String>`: routes a
//!   swallowed IPC method to a direct native handler.
//!
//! ## Limits
//!
//! - Refuses an unknown method with `Err` (mechanism: `match` fallthrough);
//!   refuses missing parameters and handler failures with `Err(String)`.

/// Route a swallowed IPC method to a direct native handler.
///
/// Returns the JSON response to send back to Wind/Sky.
///
/// # Errors
///
/// Returns `Err` for an unknown method, missing parameters (`terminal:*`,
/// `search:*` and `statusbar:*` require a first argument), or a failed file,
/// terminal or open operation.
pub async fn Fn(
	_app_handle: &AppHandle,

	method: &str,

	args: &[Value],
) -> Result<Value, String> {
	match method {
		// ── File System - direct tokio::fs ──
		// `file:readdir` is matched before `file:read` because the wire name
		// `file:read` is a prefix of `file:readdir`; the generic read arm must
		// not swallow the directory listing.
		m if m.starts_with(
			Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
		) =>
		{
			File::Readdir::Fn(args).await
		},

		m if m.starts_with(
			Store::Foundation::Vocabulary::IPC::File::Read::Const,
		) =>
		{
			File::Read::Fn(args).await
		},

		m if m.starts_with(
			Store::Foundation::Vocabulary::IPC::File::Write::Const,
		) =>
		{
			File::Write::Fn(args).await
		},

		m if m.starts_with(
			Store::Foundation::Vocabulary::IPC::File::Stat::Const,
		) =>
		{
			File::Stat::Fn(args).await
		},

		m if m.starts_with(
			Store::Foundation::Vocabulary::IPC::File::Delete::Const,
		) =>
		{
			File::Delete::Fn(args).await
		},

		m if m.starts_with(
			Store::Foundation::Vocabulary::IPC::File::Mkdir::Const,
		) =>
		{
			File::Mkdir::Fn(args).await
		},

		// ── Terminal - direct PTY ──
		m if m.starts_with("terminal:") => {
			Terminal::Fn(
				_app_handle,
				method,
				args.first().ok_or("terminal: missing params")?,
			)
			.await
		},

		// ── Search - direct ripgrep ──
		m if m.starts_with("search:") => {
			Search::Fn(args.first().ok_or("search: missing params")?).await
		},

		// ── Dialog - Mountain native ──
		m if m.starts_with("dialog:") => {
			Dialog::Fn(_app_handle, method, args).await
		},

		// ── Status bar - emit to Sky directly ──
		m if m.starts_with("statusbar:") => {
			StatusBar::Fn(
				_app_handle,
				method,
				args.first().ok_or("statusbar: missing params")?,
			)
		},

		// ── Telemetry - discard ──
		m if m.starts_with("telemetry:") => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Shim:NativeBus",
				),
			)
		},

		// ── Unknown swallowed method ──
		_ => {
			Err(format!(
				"NativeBus: no handler for swallowed method {}",
				method
			))
		},
	}
}

use serde_json::Value;
use tauri::AppHandle;

use super::{Dialog, File, Search, StatusBar, Terminal};
