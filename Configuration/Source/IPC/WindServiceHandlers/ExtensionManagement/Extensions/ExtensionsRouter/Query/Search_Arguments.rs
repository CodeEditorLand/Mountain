//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Query::Search_Arguments::Fn: Search_Arguments

/// The search query, paging and optional options of `extensions:search`.
/// Accepts the workbench substitute's positional `[text, pageSize, offset]`
/// shape, optional trailing `[sortBy, sortOrder, category, targetPlatform]`
/// values (or an options object in slot 3), or one options object first
/// (`text`/`query`, `pageSize`/`size`, `offset`, `sortBy`, `sortOrder`,
/// `category`, `targetPlatform`).
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	Arguments:&[Value],
) -> (String, u64, u64, String, String, String, String) {

	if let Some(Value::Object(Options)) = Arguments.first() {
		let Query = Options
			.get("text")
			.or_else(|| Options.get("query"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Size = Options
			.get("pageSize")
			.or_else(|| Options.get("size"))
			.and_then(Value::as_u64)
			.unwrap_or(20);

		let Offset = Options.get("offset").and_then(Value::as_u64).unwrap_or(0);

		let SortBy = Options
			.get("sortBy")
			.map(super::super::Identity::Text_Of::Fn)
			.unwrap_or_default();

		let SortOrder = Options
			.get("sortOrder")
			.map(super::Sort_Order_Text::Fn)
			.unwrap_or_default();

		let Category = Options
			.get("category")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let (Query, Extracted_Category) =
			crate::ExtensionManagement::Gallery::Options::Search_Filters::Extract_Category(
				&Query,
			);

		let Category = match Category.trim().is_empty() {
			true => Extracted_Category.unwrap_or_default(),

			false => Category,
		};

		return (
			Query,

			Size,

			Offset,

			SortBy,

			SortOrder,

			Category,

			Options
				.get("targetPlatform")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),
		);
	}

	let Query = ArgString(Arguments, 0);

	let Size = Arguments.get(1).and_then(Value::as_u64).unwrap_or(20);

	let Offset = Arguments.get(2).and_then(Value::as_u64).unwrap_or(0);

	let (SortBy, SortOrder, Category, TargetPlatform) = match Arguments.get(3) {
		Some(Value::Object(Options)) => {
			(
				Options
					.get("sortBy")
					.map(super::super::Identity::Text_Of::Fn)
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
				super::super::Identity::Text_Of::Fn(Each),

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

	let (Query, Extracted_Category) =
		crate::ExtensionManagement::Gallery::Options::Search_Filters::Extract_Category(
			&Query,
		);

	let Category = match Category.trim().is_empty() {
		true => Extracted_Category.unwrap_or_default(),

		false => Category,
	};

	(Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform)
}

use std::sync::Arc;

use Common::ExtensionManagement::ContractExtensionManagement as _;

use serde_json::{Value, json};

use crate::{
	ApplicationState::State::FeatureState::ExtensionMetadata,
	IPC::WindServiceHandlers::{
		ExtensionManagement::{
			Extension::{
				ExtensionGetManifest,
				ExtensionInstall,
				ExtensionUninstall,
			},
			Extensions::{
				ExtensionsGet::Fn as ExtensionsGet,
				ExtensionsGetAll::Fn as ExtensionsGetAll,
				ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
				ExtensionsIsActive::Fn as ExtensionsIsActive,
			},
		},
		Shared::Utilities::{
			Path::PathExtraction,
			Wire::JSONValueHelpers::ArgString::Fn as ArgString,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
