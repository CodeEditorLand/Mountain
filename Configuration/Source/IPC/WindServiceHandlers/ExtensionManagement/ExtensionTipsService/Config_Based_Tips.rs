//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionTipsService::Config_Based_Tips: config-based extension tips

/// `getConfigBasedTips(<folder>)`: matches the product's
/// `configBasedExtensionTips` against the config files under the folder.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement) fn Fn(
	Arguments:&[Value],
) -> Result<Value, String> {

	let Argument = Arguments.first().ok_or_else(|| {
		String::from(
			"extensionTipsService:getConfigBasedTips requires a folder argument",
		)
	})?;

	let Folder = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		Argument,
	)
	.map_err(|Error| {
		format!("extensionTipsService:getConfigBasedTips folder: {Error}")
	})?;

	let Scheme = Argument
		.get("scheme")
		.and_then(Value::as_str)
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.unwrap_or("file");

	let Tips = crate::ExtensionManagement::ProductDocument::Fn()
		.and_then(|Product| Product.get("configBasedExtensionTips").cloned())
		.unwrap_or(Value::Null);

	Ok(Value::Array(From_Object(
		&Tips,

		std::path::Path::new(&Folder),

		Scheme,
	)))
}

/// The config-based tip rows one product tips object and folder produce.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement) fn From_Object(
	Tips:&Value,

	Folder:&Path,

	Scheme:&str,
) -> Vec<Value> {

	let Some(Entries) = Tips.as_object() else {
		return Vec::new();
	};

	let mut Rows:Vec<Value> = Vec::new();

	for (_Key, Tip) in Entries {
		let Config_Path = Tip
			.get("configPath")
			.and_then(Value::as_str)
			.map(str::trim)
			.unwrap_or("");

		if Config_Path.is_empty() {
			continue;
		}

		let Config_Scheme = Tip
			.get("configScheme")
			.and_then(Value::as_str)
			.map(str::trim)
			.unwrap_or("");

		if !Config_Scheme.is_empty() && !Config_Scheme.eq_ignore_ascii_case(Scheme)

		{
			continue;
		}

		let Ok(Content) = std::fs::read_to_string(Folder.join(Config_Path)) else {
			continue;
		};

		let Config_Name = Tip
			.get("configName")
			.and_then(Value::as_str)
			.unwrap_or("");

		let Some(Recommendations) =
			Tip.get("recommendations").and_then(Value::as_object)

		else {
			continue;
		};

		for (Extension_ID, Recommendation) in Recommendations {
			let Pattern = Recommendation
				.get("contentPattern")
				.and_then(Value::as_str)
				.map(str::trim)
				.unwrap_or("");

			if !Pattern.is_empty() && !Pattern_Matches(Pattern, &Content) {
				continue;
			}

			Rows.push(json!({
				"configName": Config_Name,
				"extensionId": Extension_ID,
				"extensionName": Recommendation.get("name").and_then(Value::as_str).unwrap_or(""),
				"important": Recommendation.get("important").and_then(Value::as_bool).unwrap_or(false),
				"isExtensionPack": Recommendation.get("isExtensionPack").and_then(Value::as_bool).unwrap_or(false),
				"whenNotInstalled": Recommendation.get("whenNotInstalled").cloned().unwrap_or(Value::Null),
			}));
		}
	}

	Rows
}

/// JavaScript `mig` regex semantics: case-insensitive, multi-line.
fn Pattern_Matches(Pattern:&str, Content:&str) -> bool {

	let Options = Hosted::Regex::Compile::Options::CompileOptionsRow::New(
		true, true, false,
	);

	match Hosted::Regex::Compile::With_Options::Fn(Pattern, &Options) {
		Ok(Compiled) => Compiled.is_match(Content),

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: extension tips contentPattern `{Pattern}` is not a valid \
				 pattern: {Error}"
			);

			false
		},
	}
}

use std::path::Path;

use serde_json::{Value, json};

use crate::dev_log;
