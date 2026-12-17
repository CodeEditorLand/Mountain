//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileUnwatch
//!
//! ## What this is
//!
//! Wire method `file:unwatch`: unregisters a native filesystem watcher by its
//! token (argument 0, numeric or string) when an extension disposes its
//! `FileSystemWatcher` or the workspace closes.
//!
//! ## What it refuses
//!
//! - An empty/missing token: returns `null`; unregister failures:
//!   `"file:unwatch: <error>"`.

use std::sync::Arc;

use CommonLibrary::FileSystem::{Watcher, Watcher::Trait as _};
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Token = M!(Arguments
		.first()
		.and_then(|V| {
			// Handle both numeric and string tokens.
			V.as_str()
				.map(str::to_owned)
				.or_else(|| V.as_u64().map(|N| N.to_string()))
		})
		|> Default);

	if Token.is_empty() {
		return Ok(Value::Null);
	}

	dev_log!("filewatcher", "file:unwatch handle={}", Token);

	RunTime
		.Environment
		.UnregisterWatcher(Token)
		.await
		.map_err(|E| format!("file:unwatch: {E}"))?;

	Ok(Value::Null)
}
