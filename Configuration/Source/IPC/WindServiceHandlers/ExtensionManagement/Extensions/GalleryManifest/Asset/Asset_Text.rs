//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Text::Fn: Asset_Text
//!

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;

/// `getReadme`/`getChangelog`: fetch one known asset path and answer its text.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments:&[Value],

	Method:&str,

	Path:&str,
) -> Result<Value, String> {
	let Identifier = super::Asset_Identifier::Fn(Arguments, Method)?;

	let Version = super::super::Parse::Version_From_Args::Fn(Arguments);

	let URL = super::Asset_URL::Fn(&Identifier, &Version, Path)?;

	let Text = super::Fetch_Asset_Text::Fn(&URL, Method).await?;

	Ok(json!(Text))
}
