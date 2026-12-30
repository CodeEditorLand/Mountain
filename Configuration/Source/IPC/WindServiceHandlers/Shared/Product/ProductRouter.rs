//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter: product channel handlers
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `product:*`:
//!   - `product:getProductConfiguration()`: the full `product.json` document
//!     from the application root, overlaid with the identity fields resolved
//!     from the frozen product descriptor (`Surface::Freezes`, preferring the
//!     row matching `ProductFlavor`) and `LandFixTier::Baked.Resolve`
//!     (`applicationName`, `commit`, `dataFolderName`, `embedderIdentifier`,
//!     `nameLong`, `nameShort`, `quality`, `serverApplicationName`,
//!     `sharedDataFolderName`, `urlProtocol`, `version`); the overlay object
//!     alone when `product.json` is absent, unreadable or not a JSON object;
//!   - `product:getSystemVersion()`: the host OS version string from
//!     `sysinfo::System::os_version`, falling back to `std::env::consts::OS`;
//!   - unknown `product:*` commands return `None`.
//! - `MUST` preserve every non-identity product.json field
//!   (`extensionsGallery`, `extensionEnabledApiProposals`, ...) verbatim and
//!   default `extensionEnabledApiProposals` to `{}` only when it is absent or
//!   not an object.
//!
//! ## Limits
//!
//! - Does not expose per-field getters beyond the full configuration object and
//!   the OS version string.
//! - Reads `product.json` on each call; nothing is cached.

pub mod Identity_Fields;

pub mod Unquote;

pub mod Frozen_Identity;

pub mod Identity_Overlay;

pub mod Product_Configuration;

pub mod System_Version;

pub mod Route;

#[cfg(test)]
mod Test {
	/// The product configuration carries the frozen identity fields and the
	/// proposals object; runtime proposal grants are preserved by
	/// `Product_Configuration::Resolve`; the system version is non-empty and
	/// unknown commands are refused.
	#[test]
	fn product_route_answers_configuration_and_system_version() {
		let Config = Route("product:getProductConfiguration", &[])
			.expect("known command")
			.expect("configuration");

		assert_eq!(Config["applicationName"], json!("fiddee"));

		assert_eq!(Config["nameShort"], json!("FIDDEE"));

		assert_eq!(Config["version"], json!("1.118.0"));

		assert!(Config["extensionEnabledApiProposals"].is_object(), "{Config}");

		let Version = Route("product:getSystemVersion", &[])
			.expect("known command")
			.expect("system version");

		assert!(
			Version.as_str().is_some_and(|Text| !Text.is_empty()),
			"{Version}"
		);

		assert!(Route("product:unknown", &[]).is_none());
	}

	use serde_json::json;

	use super::Route::Fn as Route;
}
