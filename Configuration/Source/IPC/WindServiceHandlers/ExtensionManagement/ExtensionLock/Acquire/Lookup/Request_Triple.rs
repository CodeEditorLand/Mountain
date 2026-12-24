//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Lookup::Request_Triple: read request triple
//!

/// Reads `(windowId, requestId, extensionId)` from either
/// `[requestId, extensionId]` or the proxy shape
/// `[windowId, requestId, extensionId]`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire) fn Fn(Arguments:&[Value]) -> Option<(Option<String>, &str, &str)> {
	let (WindowID, Request_Index, Extension_Index) = match Arguments.first() {
		// The plain `[requestId, extensionId]` shape. A string first argument
		// followed by a numeric second argument is not the proxy shape (the
		// proxy's second argument is a request-id string), so a string window
		// label such as `"main"` still routes through the proxy arm below.
		Some(Value::String(_))
			if Arguments.get(1).is_some_and(|Each| Each.is_number()) =>
		{
			(None, 0, 1)
		},

		Some(First) if Arguments.len() >= 3 => {
			let WindowID = match First {
				Value::String(Text) => Some(Text.clone()),

				Value::Number(Number) => Some(Number.to_string()),

				_ => None,
			};

			(WindowID, 1, 2)
		},

		_ => (None, 0, 1),
	};

	let RequestID = Arguments.get(Request_Index).and_then(Value::as_str)?;

	let ExtensionID = Arguments.get(Extension_Index).and_then(Value::as_str)?;

	Some((WindowID, RequestID, ExtensionID))
}

use serde_json::Value;
