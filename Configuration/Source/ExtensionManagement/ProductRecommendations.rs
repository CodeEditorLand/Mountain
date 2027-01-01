//! # LibraryMountain::ExtensionManagement::ProductRecommendations: product-configured extension recommendations
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: reads the product document's
//!   `extensionRecommendations` map and answers a JSON array of the extension
//!   identifiers it names (keys whose value is a recommendation-condition
//!   object), sorted by key. With no `extensionRecommendations` object it
//!   answers `[]`; the product configures no recommendations, which is the
//!   truthful answer rather than an invented list.
//! - `Ids(<Recommendations>) -> Vec<String>`: the pure key extraction.
//! - `MUST` read the product through `ProductDocument::Fn`, the one product
//!   document reader.
//!
//! ## Limits
//!
//! - Only the product-scoped recommendation source is read. Workspace
//!   `.vscode/extensions.json` recommendations, config/executable tips and a
//!   registry recommendation feed are separate sources and are not merged.
//! - The wire answer is a JSON array of identifier strings; the pinned upstream
//!   VS Code 1.152 extension-management channel carries no
//!   `getRecommendations` command, so no upstream caller pins a richer shape.

/// The product-configured recommended extension identifiers as a JSON array.
pub fn Fn() -> Result<Value, String> {

	let Recommendations = crate::ExtensionManagement::ProductDocument::Fn()
		.and_then(|Product| Product.get("extensionRecommendations").cloned())
		.unwrap_or(Value::Null);

	Ok(json!(Ids(&Recommendations)))
}

/// The identifier keys of a recommendation map (condition objects only).
pub(super) fn Ids(Recommendations:&Value) -> Vec<String> {

	Recommendations
		.as_object()
		.map(|Entries| {
			Entries
				.iter()
				.filter(|(_, Condition)| Condition.is_object())
				.map(|(ID, _)| ID.clone())
				.collect()
		})
		.unwrap_or_default()
}

#[cfg(test)]
mod Test {
	/// Identifier keys are read from a recommendation map; non-object values and
	/// a missing map answer no identifiers.
	#[test]
	fn reads_recommendation_identifiers() {
		let Recommendations = json!({
			"dbaeumer.vscode-eslint": { "onFileOpen": [] },
			"esbenp.prettier-vscode": { "onFileOpen": [] }
		});

		assert_eq!(
			super::Ids(&Recommendations),

			vec![
				"dbaeumer.vscode-eslint".to_string(),

				"esbenp.prettier-vscode".to_string()
			]
		);

		assert!(super::Ids(&json!(null)).is_empty());

		assert!(super::Ids(&json!({ "a.b": true })).is_empty());
	}

	use serde_json::json;
}

use serde_json::{Value, json};
