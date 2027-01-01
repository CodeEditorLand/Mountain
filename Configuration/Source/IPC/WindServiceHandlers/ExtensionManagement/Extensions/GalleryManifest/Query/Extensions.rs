//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Query::Extensions::Fn: Extensions

/// `getExtensions`/`query`: registry rows for the named identifiers.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments: &[Value],
) -> Result<Value, String> {
	let Identifiers = super::super::Parse::Identifiers_From_Args::Fn(Arguments);

	if Identifiers.is_empty() {
		return Ok(Value::Array(Vec::new()));
	}

	let TargetPlatform =
		super::super::Parse::Target_Platform_From_Args::Fn(Arguments);

	let Options =
		Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
			Arguments,
		);

	(match Identifiers.len() > 1 {
		true => {
			Gallery::API::Query::Query_Latest_Options::Fn(
				&Identifiers,
				&TargetPlatform,
				&Options,
			)
			.await
		},

		false => {
			Gallery::API::Query::Query_With_Options::Fn(
				&Identifiers,
				"",
				&TargetPlatform,
				&Options,
			)
			.await
		},
	})
	.map(Value::Array)
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
