//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Uri::Fn: Asset_Uri

/// `getAssetUri`: answer the resolved asset URL without fetching it.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments:&[Value],
) -> Result<Value, String> {
	let (Identifier, Version, Path) =
		super::Asset_Request::Fn(Arguments, "getAssetUri")?;

	super::Asset_URL::Fn(&Identifier, &Version, &Path).map(|URL| json!(URL))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
