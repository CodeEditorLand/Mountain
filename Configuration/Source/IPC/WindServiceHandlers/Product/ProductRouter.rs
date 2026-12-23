//! # LibraryMountain::IPC::WindServiceHandlers::Product::ProductRouter: product channel handlers
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `product:*`:
//!   - `product:getProductConfiguration()`: the full `product.json` document
//!     from the application root, overlaid with the identity fields resolved
//!     from the frozen product descriptor (`Surface::Freezes`, preferring the
//!     row matching `ProductFlavor`) and `LandFixTier::Resolve`
//!     (`applicationName`, `commit`, `dataFolderName`, `embedderIdentifier`,
//!     `nameLong`, `nameShort`, `quality`, `serverApplicationName`,
//!     `sharedDataFolderName`, `urlProtocol`, `version`); the overlay object
//!     alone when `product.json` is absent, unreadable or not a JSON object;
//!   - `product:getSystemVersion()`: the host OS version string from
//!     `sysinfo::System::os_version`, falling back to `std::env::consts::OS`;
//!   - unknown `product:*` commands return `None`.
//! - `MUST` preserve every non-identity product.json field
//!   (`extensionsGallery`, ...) verbatim and default
//!   `extensionEnabledApiProposals` to `{}` when it is absent.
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

/// Unquotes one frozen JSON string literal, or returns it verbatim.
fn Unquote(Raw:&str) -> String {
	match serde_json::from_str::<String>(Raw) {
		Ok(Text) => Text,

		Err(_) => Raw.to_string(),
	}
}

/// The frozen product identity value for `Field`, preferring the row that
/// matches the `ProductFlavor` environment value.
fn Frozen_Identity(Field:&str) -> Option<String> {
	let Variant = std::env::var("ProductFlavor").unwrap_or_default();

	let mut Fallback:Option<&'static str> = None;

	for (_, Row_Variant, Kind, _, Row_Key, Raw, ..) in
		crate::Surface::Freezes::ALL
	{
		if *Kind != "Product" || *Row_Key != Field {
			continue;
		}

		if !Variant.is_empty() && *Row_Variant == Variant {
			return Some(Unquote(Raw));
		}

		if Fallback.is_none() {
			Fallback = Some(*Raw);
		}
	}

	Fallback.map(Unquote)
}

/// Resolves every identity field through the frozen descriptor, then the
/// generated tier table.
fn Identity_Overlay() -> Map<String, Value> {
	let mut Fields = Map::new();

	for (Field, Tier_Key) in Identity_Fields {
		let Resolved = Frozen_Identity(Field)
			.or_else(|| crate::LandFixTier::Resolve(*Tier_Key));

		if let Some(Resolved) = Resolved {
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

	let mut Fields = match Document {
		Some(Value::Object(mut Fields)) => {
			for (Field, Resolved) in Overlay {
				Fields.insert(Field, Resolved);
			}

			Fields
		},

		_ => Overlay,
	};

	// VS Code reads `extensionEnabledApiProposals` unguarded when matching
	// enabled API proposals; the empty object keeps that read safe when
	// product.json is missing or omits the field.
	Fields
		.entry("extensionEnabledApiProposals".to_string())
		.or_insert_with(|| json!({}));

	Value::Object(Fields)
}

/// The host OS version string, falling back to the OS name.
fn System_Version() -> String {
	sysinfo::System::os_version()
		.filter(|Version| !Version.trim().is_empty())
		.unwrap_or_else(|| std::env::consts::OS.to_string())
}

/// Dispatches one `product:*` command, or `None` when unknown.
pub(crate) fn Route(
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

#[cfg(test)]
mod Test {
	use super::Route;
	use serde_json::json;

	/// The product configuration carries the frozen identity fields and the
	/// proposals object; the system version is non-empty and unknown commands
	/// are refused.
	#[test]
	fn product_route_answers_configuration_and_system_version() {
		let Config = Route("product:getProductConfiguration", &[])
			.expect("known command")
			.expect("configuration");

		assert_eq!(Config["applicationName"], json!("fiddee"));

		assert_eq!(Config["nameShort"], json!("FIDDEE"));

		assert_eq!(Config["version"], json!("1.118.0"));

		assert!(
			Config["extensionEnabledApiProposals"].is_object(),
			"{Config}"
		);

		let Version = Route("product:getSystemVersion", &[])
			.expect("known command")
			.expect("system version");

		assert!(
			Version.as_str().is_some_and(|Text| !Text.is_empty()),
			"{Version}"
		);

		assert!(Route("product:unknown", &[]).is_none());
	}
}
