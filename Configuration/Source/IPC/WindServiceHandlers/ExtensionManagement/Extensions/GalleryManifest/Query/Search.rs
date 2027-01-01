//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Query::Search::Fn: Search

/// `search`: gallery search with the workbench's positional/options shape.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	Arguments: &[Value],
) -> Result<Value, String> {
	let (Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform) =
		super::super::Parse::Search_Params::Fn(Arguments);

	let Options =
		Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
			Arguments,
		);

	Gallery::API::Search::Search_With_Options::Fn(
		&Query,
		Offset,
		Size,
		&SortBy,
		&SortOrder,
		&Category,
		&TargetPlatform,
		&Options,
	)
	.await
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
