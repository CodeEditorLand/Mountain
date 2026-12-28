//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Product_Configuration::Resolve: Resolve
//!
//! ## Contract
//!
//! - `Resolve(Product:Option<Value>, Overlay:Map<String, Value>) -> Value`:
//!   overlay the frozen identity fields onto the runtime product document and
//!   keep the document's `extensionEnabledApiProposals` object intact.
//! - `MUST` preserve the runtime product's `extensionEnabledApiProposals` map
//!   verbatim when it is an object, so grants authored for shipped built-ins
//!   reach VS Code (mechanism: the object is never replaced or rebuilt).
//! - `MUST` default `extensionEnabledApiProposals` to `{}` when the product
//!   document is absent, is not an object, or omits the field or holds a
//!   non-object value (mechanism: the explicit object check before insertion).
//!
//! ## Limits
//!
//! - Does not read files, manifests or the application root; `Fn` supplies the
//!   parsed product document and the frozen overlay.
//! - Does not validate proposal names or extension identifiers; VS Code owns
//!   that filtering when it builds its proposed-API map.

/// Apply the frozen identity overlay while preserving the runtime API proposal
/// grants.
pub(super) fn Resolve(
	Product:Option<Value>,

	Overlay:Map<String, Value>,
) -> Value {

	let mut Fields = match Product {
		Some(Value::Object(mut Fields)) => {
			for (Field, Resolved) in Overlay {
				Fields.insert(Field, Resolved);
			}

			Fields
		},

		_ => Overlay,
	};

	if !Fields.get("extensionEnabledApiProposals").is_some_and(Value::is_object)

	{
		Fields.insert("extensionEnabledApiProposals".to_string(), json!({}));
	}

	Value::Object(Fields)
}

use serde_json::{Map, Value, json};

#[cfg(test)]
mod Tests {
	use serde_json::{Map, Value, json};

	use super::Resolve;

	/// The runtime product's grants survive the identity overlay: git keeps
	/// `workspaceFolderLocations`, npm keeps `terminalQuickFixProvider`, and
	/// the other runtime fields remain present.
	#[test]
	fn preserves_runtime_extension_api_proposals() {
		let Runtime = json!({
			"extensionEnabledApiProposals": {
				"vscode.git": ["workspaceFolderLocations", "workspaceTrust"],
				"vscode.npm": ["terminalQuickFixProvider"]
			},
			"extensionsGallery": { "serviceUrl": "https://open-vsx.org/api" },
			"nameShort": "stale"
		});

		let mut Overlay = Map::new();

		Overlay.insert("nameShort".to_string(), json!("FIDDEE"));

		let Resolved = Resolve(Some(Runtime), Overlay);

		assert_eq!(Resolved["nameShort"], json!("FIDDEE"));

		assert_eq!(
			Resolved["extensionEnabledApiProposals"]["vscode.git"],

			json!(["workspaceFolderLocations", "workspaceTrust"])
		);

		assert_eq!(
			Resolved["extensionEnabledApiProposals"]["vscode.npm"],

			json!(["terminalQuickFixProvider"])
		);

		assert_eq!(
			Resolved["extensionsGallery"]["serviceUrl"],

			json!("https://open-vsx.org/api")
		);
	}

	/// An absent product document, an absent field and a non-object value all
	/// fall back to the safe empty object.
	#[test]
	fn defaults_absent_or_non_object_proposals_to_empty_object() {
		let Absent = Resolve(None, Map::new());

		assert_eq!(Absent["extensionEnabledApiProposals"], json!({}));

		let Missing =
			Resolve(Some(json!({ "nameShort": "FIDDEE" })), Map::new());

		assert_eq!(Missing["extensionEnabledApiProposals"], json!({}));

		let Invalid = Resolve(
			Some(
				json!({ "extensionEnabledApiProposals": ["not", "an", "object"] }),
			),

			Map::new(),
		);

		assert_eq!(Invalid["extensionEnabledApiProposals"], json!({}));

		let Not_An_Object = Resolve(Some(Value::Null), Map::new());

		assert_eq!(Not_An_Object["extensionEnabledApiProposals"], json!({}));
	}
}
