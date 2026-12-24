//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_URL::Fn: Asset_URL
//!

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;

/// The gallery asset URL for one `publisher.name` identifier, version and
/// asset path. Uses `extensionsGallery.resourceUrlTemplate` when product.json
/// names one, else the Open VSX file endpoint layout.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Identifier:&str,

	Version:&str,

	Path:&str,
) -> Result<String, String> {
	let (Publisher, Name) = Identifier.split_once('.').ok_or_else(|| {
		format!(
			"extensionGallery: `{Identifier}` is not a `publisher.name` \
			 identifier"
		)
	})?;

	let Version = match Version.trim() {
		"" => "latest",

		Value => Value,
	};

	if !super::Safe_Asset_Segment::Fn(Publisher, false) || !super::Safe_Asset_Segment::Fn(Name, false)
	{
		return Err(format!(
			"extensionGallery: unsafe extension identifier `{Identifier}`"
		));
	}

	if !super::Safe_Asset_Segment::Fn(Version, false) {
		return Err(format!("extensionGallery: unsafe version `{Version}`"));
	}

	if !super::Safe_Asset_Segment::Fn(Path, true) {
		return Err(format!("extensionGallery: unsafe asset path `{Path}`"));
	}

	let Template = super::super::Contract::Product_Gallery::Fn()
		.and_then(|Gallery| {
			Gallery
				.get("resourceUrlTemplate")
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.unwrap_or_else(|| {
			format!(
				"{}/{{publisher}}/{{name}}/{{version}}/file/{{path}}",
				Common::Probe::Gallery::Service::Const
			)
		});

	Ok(Template
		.replace("{publisher}", Publisher)
		.replace("{name}", Name)
		.replace("{version}", Version)
		.replace("{path}", Path))
}
