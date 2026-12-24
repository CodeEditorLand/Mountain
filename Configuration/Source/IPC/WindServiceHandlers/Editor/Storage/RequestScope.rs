//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::RequestScope: storage request scope
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[Value]) -> bool`: returns `true` for the global scope and
//!   `false` for the workspace scope. A request object (`storage:getItems` /
//!   `storage:updateItems` wire shape) selects workspace scope when its
//!   `workspace` field is present and non-null; an absent field, a null field,
//!   a profile-only request and a non-object argument all select global scope.
//! - `MUST` treat `applicationShared: true` as global (the `workspace` field is
//!   absent in that request shape).
//!
//! ## Limits
//!
//! - Profiles are not a separate Mountain scope: a request with `profile` but
//!   no `workspace` reads and writes global storage.
//! - Does not inspect any other request field.

/// Whether the storage request in `Arguments` addresses global storage.
pub(crate) fn Fn(Arguments:&[Value]) -> bool {
	match Arguments.first().and_then(Value::as_object) {
		Some(Request) => {
			let ApplicationShared = Request
				.get("applicationShared")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			ApplicationShared
				|| Request
					.get("workspace")
					.map_or(true, |Workspace| Workspace.is_null())
		},

		None => true,
	}
}

#[cfg(test)]
mod Test {

	/// A workspace request object selects workspace scope; every other shape
	/// selects global scope.
	#[test]
	fn workspace_field_selects_workspace_scope() {
		assert!(Fn(&[]));

		assert!(Fn(&[json!({})]));

		assert!(Fn(&[json!({ "workspace": null })]));

		assert!(Fn(&[json!({ "profile": { "id": "p" } })]));

		assert!(Fn(&[
			json!({ "applicationShared": true, "workspace": { "id": "w" } })
		]));

		assert!(!Fn(&[json!({ "workspace": { "id": "w" } })]));
	}

	use serde_json::json;

	use super::*;
}

use serde_json::Value;
