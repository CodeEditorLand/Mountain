//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity_Fields::Const: Identity_Fields

/// The frozen identity fields overlaid onto the product document, in
/// `(field, tier key)` order. `sharedDataFolderName` shares the data-folder
/// key with `dataFolderName`, matching the boot initialization data.
pub(super) const Const:&[(&str, &str)] = &[
	("applicationName", "ProductApplicationName"),

	("commit", "ProductCommit"),

	("dataFolderName", "ProductDataFolderName"),

	("embedderIdentifier", "ProductEmbedderIdentifier"),

	("nameLong", "ProductNameLong"),

	("nameShort", "ProductNameShort"),

	("quality", "ProductQuality"),

	("serverApplicationName", "ProductServerApplicationName"),

	("sharedDataFolderName", "ProductDataFolderName"),

	("urlProtocol", "ProductURLProtocol"),

	("version", "ProductVersion"),
];

use serde_json::{Map, Value, json};
