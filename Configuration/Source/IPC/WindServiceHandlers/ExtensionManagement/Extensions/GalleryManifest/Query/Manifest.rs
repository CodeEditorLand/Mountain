//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Query::Manifest::Fn: Manifest

/// `getManifest`: the static product gallery object, a local VSIX manifest or
/// a gallery extension's manifest read from its downloaded VSIX.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments:&[Value],
) -> Result<Value, String> {

	// A local VSIX path (bare string or path object) delegates to the
	// extension manifest reader before identifier parsing, because every
	// bare string also parses as an identifier.
	if let Some(First) = Arguments.first() {
		if let Ok(Path) =
			crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
				First,
			) {
			if Hosted::Text::Ends_Ignore_ASCII_Case::Fn(&Path, ".vsix")

				|| std::path::Path::new(&Path).is_file()

			{
				return crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionGetManifest::Fn(
					Arguments.to_vec(),
				)
				.await;
			}
		}
	}

	// A bare string without a `publisher.name` dot names a manifest source
	// rather than an extension id (for example the gallery itself), so it
	// falls through to the static product gallery object.
	let Identifier = Arguments
		.first()
		.and_then(super::super::Parse::Identifier_From_Value::Fn)
		.filter(|Identifier| {
			match Arguments.first() {
				Some(Value::String(_)) => Identifier.contains('.'),

				_ => true,
			}
		});

	let Some(Identifier) = Identifier else {
		return super::super::Contract::Product_Gallery::Fn().ok_or_else(
			|| {
				String::from(
					"extensionGallery:getManifest: product.json has no \
				 extensionsGallery object",
				)
			},
		);
	};

	let Version = super::super::Parse::Version_From_Args::Fn(Arguments);

	let TargetPlatform =
		super::super::Parse::Target_Platform_From_Args::Fn(Arguments);

	let Options = Gallery::Options::Query_Options::Struct::From_Args(Arguments);

	// Opt-in `ReactorExtensionState` + `LAND_EXTENSION_INSTALL_PROACTOR`:
	// single-flight the VSIX download that backs the manifest read through the
	// bounded proactor; otherwise keep the direct download unchanged. The
	// archive read itself stays in this handler.
	#[cfg(feature = "ReactorExtensionState")]
	let VSIX = if crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Enabled()

	{
		crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Download(
			&Identifier,

			&Version,

			&TargetPlatform,

			&Options,
		)
		.await?
	} else {
		Gallery::API::Download::Download_With_Options::Fn(
			&Identifier,

			&Version,

			&TargetPlatform,

			&Options,
		)
		.await?
	};

	#[cfg(not(feature = "ReactorExtensionState"))]
	let VSIX = Gallery::API::Download::Download_With_Options::Fn(
		&Identifier,

		&Version,

		&TargetPlatform,

		&Options,
	)
	.await?;

	let VSIXPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(&VSIX)
		.map_err(|Error| {
			format!("extensionGallery:getManifest: VSIX path: {Error}")
		})?;

	crate::ExtensionManagement::VSIXInstaller::Archive::Read::ReadFullManifest::Fn(
		std::path::Path::new(&VSIXPath),
	)
	.map_err(|Error| format!("extensionGallery:getManifest: {Error}"))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
