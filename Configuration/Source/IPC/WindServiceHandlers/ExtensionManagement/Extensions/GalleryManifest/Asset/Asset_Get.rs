//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Get::Fn: Asset_Get

/// `getAsset`: fetch the named asset path and answer its text.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments:&[Value],
) -> Result<Value, String> {

	let (Identifier, Version, Path) =
		super::Asset_Request::Fn(Arguments, "getAsset")?;

	Ok(json!(
		super::Fetch_Asset_Text::Fn(
			&super::Asset_URL::Fn(&Identifier, &Version, &Path)?,

			"getAsset"
		)
		.await?
	))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
