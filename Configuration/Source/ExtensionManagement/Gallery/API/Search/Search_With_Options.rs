//! # LibraryMountain::ExtensionManagement::Gallery::API::Search::Search_With_Options: Search_With_Options

/// Optioned gallery search with pre-release and `engines.vscode`
/// compatibility filters. See `Search_With`.
///
/// # Errors
///
/// Same as `Search`.
pub async fn Fn(
	Query: &str,

	Offset: u64,

	Size: u64,

	SortBy: &str,

	SortOrder: &str,

	Category: &str,

	TargetPlatform: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Result<Value, String> {
	let Parsed = Search_Filters::Extract(Query);

	let Text = Parsed.Text.as_str();

	let Effective_Category = match Category.trim().is_empty() {
		true => Parsed.Categories.first().cloned().unwrap_or_default(),

		false => Category.trim().to_string(),
	};

	// Open VSX exposes no featured curation, so a `featured` request cannot be
	// answered truthfully; refuse it instead of searching the literal word.
	if Parsed.Featured {
		return Err(String::from(
			"gallery: the `featured` filter is marketplace-only; the Open VSX \
			 registry has no featured set to search",
		));
	}

	// A blank query is the workbench's default Marketplace view, not a
	// "nothing to search" sentinel: ask the registry for the most-installed
	// extensions unless the caller named a sort.
	let (Effective_SortBy, mut Effective_SortOrder) = match (
		Text.trim().is_empty() && SortBy.trim().is_empty(),
		SortOrder.trim().is_empty(),
	) {
		(true, true) => ("downloadCount", "desc"),

		(true, false) => ("downloadCount", SortOrder),

		_ => (SortBy, SortOrder),
	};

	// Count/rating/date sorts are most useful newest/highest first when the
	// caller did not name an order.
	if Effective_SortOrder.trim().is_empty()
		&& matches!(
			Normalize_SortBy::Fn(Effective_SortBy),
			Some("downloadCount" | "averageRating" | "timestamp")
		) {
		Effective_SortOrder = "desc";
	}

	// Text sorts read naturally A→Z when the caller did not name an order.
	if Effective_SortOrder.trim().is_empty()
		&& Client_Sort_Key::Fn(Effective_SortBy).is_some()
	{
		Effective_SortOrder = "asc";
	}

	let mut Endpoint = M!((url::Url::parse(&format!(
		"{}/-/search",

		Common::Probe::Gallery::Service()
	))) |> Context("gallery: invalid search URL"))?;

	{
		let mut Pairs = Endpoint.query_pairs_mut();

		Pairs
			.append_pair("query", Text)
			.append_pair("offset", &Offset.to_string())
			.append_pair("size", &Size.to_string())
			.append_pair("includeAllVersions", "true");

		if let Some(Sort) = Normalize_SortBy::Fn(Effective_SortBy) {
			Pairs.append_pair("sortBy", Sort);
		}

		if let Some(Order) = Normalize_SortOrder::Fn(Effective_SortOrder) {
			Pairs.append_pair("sortOrder", Order);
		}

		if !Effective_Category.trim().is_empty() {
			Pairs.append_pair("category", Effective_Category.trim());
		}
	}

	dev_log!(
		"extensions",
		"gallery: search '{}' offset={} size={} category='{}' source='{}'",
		Text,
		Offset,
		Size,
		Effective_Category,
		Options.Source
	);

	let Response = Send_With_Retry::Fn(Endpoint.as_str())
		.await
		.map_err(|Error| format!("gallery: search request failed: {Error}"))?;

	if !Response.status().is_success() {
		return Err(format!("gallery: search answered {}", Response.status()));
	}

	let Body: Value = M!((Response
		.json()
		.await) |> Context("gallery: search body unreadable"))?;

	let Entries = Body
		.get("extensions")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Preferred =
		Hosted::ExtensionCompatibility::TargetPlatform::Preferred_Platform::Fn(
			TargetPlatform,
		);

	let Excluded: Vec<String> =
		Options.Exclude.iter().map(|Each| Each.to_lowercase()).collect();

	let mut Gallery: Vec<Value> = Entries
		.iter()
		.filter(|Entry| {
			if Excluded.is_empty() {
				return true;
			}

			let ID = format!(
				"{}.{}",
				Entry.get("namespace").and_then(Value::as_str).unwrap_or(""),
				Entry.get("name").and_then(Value::as_str).unwrap_or("")
			);

			!Excluded.iter().any(|Each| Each.eq_ignore_ascii_case(&ID))
		})
		.filter_map(|Entry| To_Extension::Fn(Entry, &Preferred, Options))
		.collect();

	// Open VSX search entries carry no tags; a `tag:` filter reads the
	// extension's detail row and keeps entries that name every requested tag.
	if !Parsed.Tags.is_empty() {
		let mut Kept: Vec<Value> = Vec::new();

		for Each in Gallery {
			let ID = Each
				.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let Some((Namespace, Name)) = ID.split_once('.') else {
				continue;
			};

			let Some(Tags) = Detail_Tags::Fn(Namespace, Name).await else {
				continue;
			};

			if Parsed.Tags.iter().all(|Wanted| {
				Tags.iter().any(|Tag| Tag.eq_ignore_ascii_case(Wanted))
			}) {
				Kept.push(Each);
			}
		}

		Gallery = Kept;
	}

	if let Some(Key) = Client_Sort_Key::Fn(Effective_SortBy) {
		let Descending = !matches!(
			Normalize_SortOrder::Fn(Effective_SortOrder),
			Some("asc")
		);

		Gallery.sort_by(|Left, Right| {
			let Compared =
				Sort_Value::Fn(Left, Key).cmp(&Sort_Value::Fn(Right, Key));

			match Descending {
				true => Compared.reverse(),

				false => Compared,
			}
		});
	}

	let Total = Body
		.get("totalSize")
		.and_then(Value::as_u64)
		.unwrap_or(Gallery.len() as u64);

	Ok(json!({ "galleryExtensions": Gallery, "total": Total }))
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::{
	ExtensionManagement::Gallery::{
		Options::{Query_Options, Search_Filters},
		Sort::{
			Client_Sort_Key,
			Normalize_SortBy,
			Normalize_SortOrder,
			Sort_Value,
		},
		Transport::{Detail_Tags, Send_With_Retry},
		Version::Shape::To_Extension,
	},
	dev_log,
};
