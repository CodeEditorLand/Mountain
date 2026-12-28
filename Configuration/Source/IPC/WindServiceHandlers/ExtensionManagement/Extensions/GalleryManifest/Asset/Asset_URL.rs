//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_URL::Fn: Asset_URL

/// The gallery asset URL for one `publisher.name` identifier, version and
/// asset path. Uses `extensionsGallery.resourceUrlTemplate` from the product
/// document when it names one, else the template the Common gallery probe read
/// from the same authored `product.json` (`Resource_URL_Template`, or the
/// service root plus the registry file layout when even that is absent).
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

	if !super::Safe_Asset_Segment::Fn(Publisher, false)

		|| !super::Safe_Asset_Segment::Fn(Name, false)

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
			let Template = Common::Probe::Gallery::Resource_URL_Template();

			if Template.is_empty() {
				format!(
					"{}/{{publisher}}/{{name}}/{{version}}/file/{{path}}",

					Common::Probe::Gallery::Service()
				)
			} else {
				Template.to_string()
			}
		});

	Ok(Template
		.replace("{publisher}", Publisher)
		.replace("{name}", Name)
		.replace("{version}", Version)
		.replace("{path}", Path))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
