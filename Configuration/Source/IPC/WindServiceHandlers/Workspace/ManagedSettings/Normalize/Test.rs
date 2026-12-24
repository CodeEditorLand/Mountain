//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Test: managed settings normalization tests
//!

	/// Scalar leaves flatten into dot keys; structured keys become JSON
	/// strings.
	#[test]
	fn scalar_leaves_flatten_and_structured_keys_encode() {
		// `vscode.allowedHarnesses` is nested upstream (`readNestedManagedKey`
		// splits on `.`); a flat literal key with a dot is not a structured
		// key.
		let Raw = json!({
			"permissions": { "allow": ["Bash(ls)"], "defaultMode": "assisted" },
			"telemetry": { "enabled": true },
			"vscode": { "allowedHarnesses": ["local"] },
		});

		let Bag = Managed::Fn(&Raw);

		assert_eq!(Bag["permissions.defaultMode"], "assisted");

		assert_eq!(Bag["permissions.allow"], "[\"Bash(ls)\"]");

		assert_eq!(Bag["telemetry.enabled"], true);

		assert_eq!(Bag["vscode.allowedHarnesses"], "[\"local\"]");
	}

	/// An object-shaped whole block with no leaves keeps a `{}` anchor.
	#[test]
	fn empty_whole_block_keeps_an_anchor() {
		assert_eq!(
			Managed::Fn(&json!({ "communication": {} }))["communication"],
			"{}"
		);
	}

	/// A non-object document normalizes to an empty bag.
	#[test]
	fn non_object_document_is_empty() {
		assert_eq!(Managed::Fn(&json!([1, 2, 3])), json!({}));

		assert_eq!(Raw::Fn(&json!("text")), json!({}));
	}

	use serde_json::json;

	use super::Entry::{Managed, Raw};
