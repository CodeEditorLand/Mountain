//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterStart: `extensionHostStarter:start` handler
//!
//! ## Contract
//!
//! - `Fn(_Arguments) -> Result<Value, String>`: answers `{ "pid": <pid> }` with
//!   Cocoon's PID, falling back to Mountain's own PID when Cocoon has not
//!   spawned.
//! - `MUST NOT` spawn a host.
//!
//! ## Limits
//!
//! - The fallback PID is Mountain's, not an extension host's.
//! - Never returns `Err` and ignores `_Arguments`.

/// Reports Cocoon's PID, or Mountain's PID when Cocoon has not spawned.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	let PID =
		crate::ProcessManagement::CocoonManagement::State::GetCocoonPID::Fn()
			.unwrap_or_else(std::process::id);

	dev_log!("exthost", "extensionHostStarter:start pid={}", PID);

	Ok(json!({ "pid": PID }))
}

use serde_json::{Value, json};
