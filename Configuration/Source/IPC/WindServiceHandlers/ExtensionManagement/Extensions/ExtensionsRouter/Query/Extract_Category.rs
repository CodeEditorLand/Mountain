//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Query::Extract_Category::Fn: Extract_Category

/// Extracts a workbench `category:<value>` (or `category:"<value>"`) filter
/// from the free-text query, returning the remaining text and the category.
/// The workbench's substitute gallery forwards the raw text, so Mountain
/// parses the filter itself instead of sending `category:themes` as a search
/// term.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	Text:&str,
) -> (String, Option<String>) {
	let Lower = Text.to_ascii_lowercase();

	let Some(Index) = Lower.find("category:") else {
		return (Text.to_string(), None);
	};

	let Start = Index + "category:".len();

	let Rest = &Text[Start..];

	let (Category, End) = match Rest.strip_prefix('"') {
		Some(Quoted) => {
			match Quoted.find('"') {
				Some(Close) => {
					(Quoted[..Close].to_string(), Start + 1 + Close + 1)
				},

				None => (Quoted.to_string(), Text.len()),
			}
		},

		None => {
			let End = Rest
				.find(char::is_whitespace)
				.map(|Offset| Start + Offset)
				.unwrap_or(Text.len());

			(Rest[..End - Start].to_string(), End)
		},
	};

	let Remaining = format!("{} {}", &Text[..Index], &Text[End..]);

	let Remaining = Remaining.split_whitespace().collect::<Vec<_>>().join(" ");

	(Remaining, Some(Category))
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
