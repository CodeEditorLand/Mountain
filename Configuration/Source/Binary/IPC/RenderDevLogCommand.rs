//! # Mountain::Binary::IPC::RenderDevLogCommand
//!
//! ## What this is
//!
//! Tauri command `RenderDevLog`: bridges TypeScript-side tagged logs into
//! Mountain's `dev_log!` file sink with a `[RenderDevLog]` prefix so one
//! `Mountain.dev.log` carries the complete tag-filterable picture of a session;
//! accepts both `Tag`/`Message` and `tag`/`message` casings.
//!
//! ## What it refuses
//!
//! - An empty tag: silent no-op; tags disabled in `Trace` produce no output.

use crate::dev_log;

/// Accept BOTH casings for the tag/message parameter names so the JS
/// caller doesn't have to guess Tauri's param-case transform. In Tauri
/// v2 default convention, Rust snake_case params get mapped to/from JS
/// camelCase; Rust PascalCase params are passed through case-sensitive.
/// Callers that send `{ Tag, Message }` (PascalCase) and callers that
/// send `{ tag, message }` (snake_case) both work - the command
/// coalesces whichever is populated. Empty → silent no-op.
#[tauri::command]
pub async fn RenderDevLog(
	Tag:Option<String>,

	Message:Option<String>,

	tag:Option<String>,

	message:Option<String>,
) -> Result<(), String> {
	let ResolvedTag = M!(Tag.or(tag) |> Default);

	let ResolvedMessage = M!(Message.or(message) |> Default);

	if ResolvedTag.is_empty() {
		return Ok(());
	}

	let TagRef:&str = &ResolvedTag;

	dev_log!(TagRef, "[RenderDevLog] {}", ResolvedMessage);

	Ok(())
}
