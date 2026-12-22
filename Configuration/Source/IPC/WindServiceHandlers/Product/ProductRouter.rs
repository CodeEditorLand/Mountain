//! # LibraryMountain::IPC::WindServiceHandlers::Product::ProductRouter: product channel handlers
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `product:*`:
//!   - `product:getProductConfiguration()`: the full `product.json` document
//!     from the application root, overlaid with the identity fields resolved
//!     through `LandFixTier::Resolve` (`applicationName`, `commit`,
//!     `dataFolderName`, `embedderIdentifier`, `nameLong`, `nameShort`,
//!     `quality`, `serverApplicationName`, `sharedDataFolderName`,
//!     `urlProtocol`, `version`); the overlay object alone when `product.json`
//!     is absent, unreadable or not a JSON object;
//!   - `product:getSystemVersion()`: the host OS version string from
//!     `sysinfo::System::os_version`, falling back to `std::env::consts::OS`;
//!   - unknown `product:*` commands return `None`.
//! - `MUST` preserve every non-identity product.json field
//!   (`extensionEnabledApiProposals`, `extensionsGallery`, ...) verbatim.
//!
//! ## Limits
//!
//! - Does not expose per-field getters beyond the full configuration object
//!   and the OS version string.
//! - Reads `product.json` on each call; nothing is cached.

use serde_json::{Map, Value, json};

/// The frozen identity fields overlaid onto the product document, in
/// `(field, tier key)` order. `sharedDataFolderName` shares the data-folder
/// key with `dataFolderName`, matching the boot initialization data.
const Identity_Fields:&[(&str, &str)] = &[
	("applicationName", "ProductApplicationName"),
	("commit", "ProductCommit"),
	("dataFolderName", "ProductDataFolderName"),
	("embedderIdentifier", "ProductEmbedderIdentifier"),
	("nameLong", "ProductNameLong"),
	("nameShort", "ProductNameShort"),
	("quality", "ProductQuality"),
	("serverApplicationName", "ProductServerApplicationName"),
	("sharedDataFolderName", "ProductDataFolderName"),
	("urlProtocol", "ProductUrlProtocol"),
	("version", "ProductVersion"),
];

/// Resolves every identity field through the generated tier table.
fn Identity_Overlay() -> Map<String, Value> {
	let mut Fields = Map::new();

	for (Field, Tier_Key) in Identity_Fields {
		if let Some(Resolved) = crate::LandFixTier::Resolve(Tier_Key) {
			Fields.insert((*Field).to_string(), Value::String(Resolved));
		}
	}

	Fields
}

/// The application's product document with the frozen identity overlay.
fn Product_Configuration() -> Value {
	let Overlay = Identity_Overlay();

	let Document =
		crate::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Get::Fn()
			.and_then(|Root| {
				std::fs::read_to_string(
					std::path::Path::new(&Root).join("product.json"),
				)
				.ok()
			})
			.and_then(|Text| serde_json::from_str::<Value>(&Text).ok());

	match Document {
		Some(Value::Object(mut Fields)) => {
			for (Field, Resolved) in Overlay {
				Fields.insert(Field, Resolved);
			}

			Value::Object(Fields)
		},

		_ => {
			let mut Fields = Overlay;

			// VS Code reads `extensionEnabledApiProposals` unguarded when
			// matching enabled API proposals; the empty object keeps that
			// read safe when product.json is missing.
			Fields
				.entry("extensionEnabledApiProposals".to_string())
				.or_insert_with(|| json!({}));

			Value::Object(Fields)
		},
	}
}

/// The host OS version string, falling back to the OS name.
fn System_Version() -> String {
	sysinfo::System::os_version()
		.filter(|Version| !Version.trim().is_empty())
		.unwrap_or_else(|| std::env::consts::OS.to_string())
}

/// Dispatches one `product:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"product:getProductConfiguration" => {
			Some(Ok(Product_Configuration()))
		},

		"product:getSystemVersion" => Some(Ok(json!(System_Version()))),

		_ => None,
	}
}
