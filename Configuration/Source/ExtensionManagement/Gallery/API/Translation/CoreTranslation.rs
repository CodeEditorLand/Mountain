//! # LibraryMountain::ExtensionManagement::Gallery::API::Translation::CoreTranslation: core translation lookup

/// The parsed core-translation JSON for `Language` of one gallery extension, or
/// `None` when the extension, locale asset, fetch or parse is unavailable.
///
/// # Errors
///
/// Returns an error string for a failed identifier query (for example an unsafe
/// requested version) or a non-HTTP translation asset URL.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Identifier:&str,

	Version:&str,

	Target_Platform:&str,

	Language:&str,

	Options:&Query_Options::OptionsQuery_Options,
) -> Result<Option<Value>, String> {
	let Locale = Language.trim().to_uppercase();

	if Identifier.trim().is_empty() || Locale.is_empty() {
		return Ok(None);
	}

	let Rows = Query_With_Options::Fn(
		&[Identifier.trim().to_string()],
		Version,
		Target_Platform,
		Options,
	)
	.await?;

	let Some(Row) = Rows.first() else {
		return Ok(None);
	};

	let Asset_Type =
		format!("Microsoft.VisualStudio.Code.Translation.{Locale}");

	let URL = Row
		.get("versions")
		.and_then(Value::as_array)
		.and_then(|Versions| {
			Versions.iter().find_map(|Version_Row| {
				Version_Row
					.get("files")
					.and_then(Value::as_array)
					.and_then(|Files| {
						Files.iter().find_map(|File| {
							if File
								.get("assetType")
								.and_then(Value::as_str)
								== Some(Asset_Type.as_str())
							{
								File
									.get("source")
									.and_then(Value::as_str)
									.filter(|URL| !URL.is_empty())
									.map(str::to_string)
							} else {
								None
							}
						})
					})
			})
		});

	let Some(URL) = URL else {
		return Ok(None);
	};

	let Parsed = url::Url::parse(&URL).map_err(|Error| {
		format!(
			"gallery: invalid core translation URL for `{Identifier}`: \
			 {Error}"
		)
	})?;

	if !matches!(Parsed.scheme(), "https" | "http") {
		return Err(format!(
			"gallery: refusing non-HTTP core translation URL for \
			 `{Identifier}` (scheme `{}`)",
			Parsed.scheme()
		));
	}

	let Response = match Send_With_Retry::Fn(&URL).await {
		Ok(Response) => Response,

		Err(_) => return Ok(None),
	};

	if !Response.status().is_success() {
		return Ok(None);
	}

	match Response.json::<Value>().await {
		Ok(Body) => Ok(Some(Body)),

		Err(_) => Ok(None),
	}
}

use serde_json::Value;

use crate::ExtensionManagement::Gallery::{
	API::Query::Query_With_Options,
	Options::Query_Options,
	Transport::Send_With_Retry,
};
