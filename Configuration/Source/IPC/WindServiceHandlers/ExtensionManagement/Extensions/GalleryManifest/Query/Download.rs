//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Query::Download::Fn: Download

/// `download`: fetch the extension's VSIX and answer its `file://` URI.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments:&[Value],
) -> Result<Value, String> {

	let Identifier = Arguments
		.first()
		.and_then(super::super::Parse::Identifier_From_Value::Fn)
		.unwrap_or_default();

	if Identifier.is_empty() {
		return Err(String::from(
			"extensionGallery:download requires an extension identifier",
		));
	}

	let Version = super::super::Parse::Version_From_Args::Fn(Arguments);

	let TargetPlatform =
		super::super::Parse::Target_Platform_From_Args::Fn(Arguments);

	let Options = Gallery::Options::Query_Options::Struct::From_Args(Arguments);

	Gallery::API::Download::Download_With_Options::Fn(
		&Identifier,

		&Version,

		&TargetPlatform,

		&Options,
	)
	.await
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
