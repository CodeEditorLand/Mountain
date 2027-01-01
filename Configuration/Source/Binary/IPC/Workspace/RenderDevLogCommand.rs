//! # LibraryMountain::Binary::IPC::Workspace::RenderDevLogCommand: renderer dev-log bridge
//!
//! ## Contract
//!
//! - `RenderDevLog(Tag, Message, tag, message) -> Result<(), String>`: accepts
//!   either `Tag`/`Message` or `tag`/`message` casing, coalesces each pair with
//!   an empty default and writes `[RenderDevLog] <Message>` under the resolved
//!   tag to Mountain's `dev_log!` sink.
//! - `MUST NOT` write anything when the resolved tag is empty (mechanism: early
//!   `return Ok(())`).
//!
//! ## Limits
//!
//! - Does not filter tags itself; `dev_log!` applies the `Trace` filtering.
//! - Does not return `Err` in any current path.

/// Bridges a tagged renderer log entry into Mountain's `dev_log!` sink.
///
/// Accepts both `Tag`/`Message` and `tag`/`message` parameter casings; an
/// empty resolved tag is a silent no-op.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn RenderDevLog(
	Tag: Option<String>,

	Message: Option<String>,

	tag: Option<String>,

	message: Option<String>,
) -> Result<(), String> {
	let ResolvedTag = M!(Tag.or(tag) |> Default);

	let ResolvedMessage = M!(Message.or(message) |> Default);

	if ResolvedTag.is_empty() {
		return Ok(());
	}

	let TagRef: &str = &ResolvedTag;

	dev_log!(TagRef, "[RenderDevLog] {}", ResolvedMessage);

	Ok(())
}

use crate::dev_log;
