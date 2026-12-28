//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Text::Fn: Asset_Text

/// `getReadme`/`getChangelog`: fetch one known asset path and answer its text.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments:&[Value],

	Method:&str,

	Path:&str,
) -> Result<Value, String> {

	Ok(json!(
		super::Fetch_Asset_Text::Fn(
			&super::Asset_URL::Fn(
				&super::Asset_Identifier::Fn(Arguments, Method)?,

				&super::super::Parse::Version_From_Args::Fn(Arguments),

				Path
			)?,

			Method
		)
		.await?
	))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
