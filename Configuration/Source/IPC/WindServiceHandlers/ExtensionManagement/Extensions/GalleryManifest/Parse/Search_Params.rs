//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Search_Params::Fn: Search_Params

/// The search query, paging and options of the gallery `search` subcommand.
/// Accepts one options object (`text`/`query`, `pageSize`/`size`, `offset`,
/// `sortBy`, `sortOrder`, `category`, `targetPlatform`), the workbench
/// positional `[text, pageSize, offset, sortBy, sortOrder, category,
/// targetPlatform]` shape, or an options object in slot 3.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments:&[Value],
) -> (String, u64, u64, String, String, String, String) {

	if let Some(Value::Object(Options)) = Arguments.first() {
		let Size = Options
			.get("pageSize")
			.or_else(|| Options.get("size"))
			.and_then(Value::as_u64)
			.unwrap_or(20);

		let Offset = Options.get("offset").and_then(Value::as_u64).unwrap_or(0);

		let SortBy =
			Options.get("sortBy").map(super::Text_Of::Fn).unwrap_or_default();

		let SortOrder = Options
			.get("sortOrder")
			.map(super::Sort_Order_Text::Fn)
			.unwrap_or_default();

		let Category = Options
			.get("category")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let TargetPlatform = Options
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		return (
			Options
				.get("text")
				.or_else(|| Options.get("query"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Size,

			Offset,

			SortBy,

			SortOrder,

			Category,

			TargetPlatform,
		);
	}

	let Query = Arguments.first().map(super::Text_Of::Fn).unwrap_or_default();

	let Size = Arguments.get(1).and_then(Value::as_u64).unwrap_or(20);

	let Offset = Arguments.get(2).and_then(Value::as_u64).unwrap_or(0);

	let (SortBy, SortOrder, Category, TargetPlatform) = match Arguments.get(3) {
		Some(Value::Object(Options)) => {
			(
				Options
					.get("sortBy")
					.map(super::Text_Of::Fn)
					.unwrap_or_default(),

				Options
					.get("sortOrder")
					.map(super::Sort_Order_Text::Fn)
					.unwrap_or_default(),

				Options
					.get("category")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Options
					.get("targetPlatform")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		Some(Each) => {
			(
				super::Text_Of::Fn(Each),

				Arguments
					.get(4)
					.map(super::Sort_Order_Text::Fn)
					.unwrap_or_default(),

				Arguments
					.get(5)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Arguments
					.get(6)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		None => (String::new(), String::new(), String::new(), String::new()),
	};

	// A positional caller may omit the category slot and pass the platform
	// directly after `sortOrder`.
	let (Category, TargetPlatform) = match Arguments.get(6).is_none()

		&& super::Looks_Like_Platform::Fn(&Category)

	{
		true => (String::new(), Category),

		false => (Category, TargetPlatform),
	};

	(Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform)
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
