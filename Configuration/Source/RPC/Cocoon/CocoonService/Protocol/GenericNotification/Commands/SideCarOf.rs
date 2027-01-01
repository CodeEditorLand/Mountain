//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Commands::SideCarOf: owning sidecar
//!
//! ## Contract
//!
//! - `Fn(<Params>) -> String`: returns the non-empty `extensionId` field when
//!   present, otherwise `"cocoon-main"`, matching the generic request
//!   `registerCommand` / `unregisterCommand` handlers.
//!
//! ## Limits
//!
//! - Only a top-level string `extensionId` is read; a non-string or empty value
//!   falls back to `"cocoon-main"`.

/// Returns the owning sidecar identifier for a command notification.
pub(super) fn Fn(Params:&Value) -> String {

	let ExtensionID =
		Params.get("extensionId").and_then(Value::as_str).unwrap_or("");

	match ExtensionID.is_empty() {
		true => "cocoon-main".to_string(),

		false => ExtensionID.to_string(),
	}
}

#[cfg(test)]
mod Test {
	/// A missing, empty or non-string extensionId falls back to cocoon-main.
	#[test]
	fn Defaults_Missing_Or_Empty_Extension_To_Cocoon_Main() {
		assert_eq!(
			super::Fn(&json!({ "id": "workbench.action.files.save" })),

			"cocoon-main"
		);

		assert_eq!(super::Fn(&json!({ "extensionId": "" })), "cocoon-main");

		assert_eq!(super::Fn(&json!({ "extensionId": 7 })), "cocoon-main");

		assert_eq!(
			super::Fn(&json!({ "extensionId": "publisher.extension" })),

			"publisher.extension"
		);

		assert_eq!(super::Fn(&json!(null)), "cocoon-main");
	}

	use serde_json::json;
}

use serde_json::Value;
