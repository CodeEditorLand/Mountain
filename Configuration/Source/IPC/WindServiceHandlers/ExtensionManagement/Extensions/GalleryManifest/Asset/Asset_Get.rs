//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Get::Fn: Asset_Get
//!

/// `getAsset`: fetch the named asset path and answer its text.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let (Identifier, Version, Path) = super::Asset_Request::Fn(Arguments, "getAsset")?;

	let URL = super::Asset_URL::Fn(&Identifier, &Version, &Path)?;

	let Text = super::Fetch_Asset_Text::Fn(&URL, "getAsset").await?;

	Ok(json!(Text))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
