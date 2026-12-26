//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::View::SetVisibilityFromArguments: parse visibility
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Option<(String, bool)>`: reads `(logger, visible)` from
//!   `setVisibility` arguments, stores it, and returns it; logs a warning and
//!   returns `None` without a logger name.
//!
//! ## Limits
//!
//! - Visibility defaults to `true` when `Arguments[1]` is absent or not a
//!   boolean.

/// Reads `(logger, visible)` from `setVisibility` arguments, stores it, and
/// returns it; logs a warning and returns `None` without a logger name.
pub fn Fn(Arguments:&[Value]) -> Option<(String, bool)> {

	let First = Arguments.first()?;

	let Name =
		crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of(First)
			.or_else(|| {
				First
					.get("path")
					.and_then(Value::as_str)
					.filter(|Path| !Path.is_empty())
					.map(String::from)
			});

	let Some(Name) = Name else {
		dev_log!(
			"vscode-log",

			"warn: [LoggerRegistry] setVisibility without a logger name"
		);

		return None;
	};

	let Visible = Arguments.get(1).and_then(Value::as_bool).unwrap_or(true);

	SetVisibility::Fn(Name.clone(), Visible);

	Some((Name, Visible))
}

use serde_json::Value;

use super::SetVisibility;

use crate::dev_log;
