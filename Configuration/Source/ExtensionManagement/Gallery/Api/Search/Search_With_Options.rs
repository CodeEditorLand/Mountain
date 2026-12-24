//! # LibraryMountain::ExtensionManagement::Gallery::Api::Search::Search_With_Options: Search_With_Options

/// Optioned gallery search with pre-release and `engines.vscode`
/// compatibility filters. See `Search_With`.
///
/// # Errors
///
/// Same as `Search`.
pub async fn Fn(
	Query:&str,

	Offset:u64,

	Size:u64,

	SortBy:&str,

	SortOrder:&str,

	Category:&str,

	TargetPlatform:&str,

	Options:&Query_Options::Struct,
) -> Result<Value, String> {
	// A blank query is the workbench's default Marketplace view, not a
	// "nothing to search" sentinel: ask the registry for the most-installed
	// extensions unless the caller named a sort.
	let (Effective_SortBy, mut Effective_SortOrder) = match (
		Query.trim().is_empty() && SortBy.trim().is_empty(),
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

	let mut Endpoint = url::Url::parse(&format!(
		"{}/-/search",
		Common::Probe::Gallery::Service
	))
	.map_err(|Error| format!("gallery: invalid search URL: {Error}"))?;

	{
		let mut Pairs = Endpoint.query_pairs_mut();

		Pairs
			.append_pair("query", Query)
			.append_pair("offset", &Offset.to_string())
			.append_pair("size", &Size.to_string())
			.append_pair("includeAllVersions", "true");

		if let Some(Sort) = Normalize_SortBy::Fn(Effective_SortBy) {
			Pairs.append_pair("sortBy", Sort);
		}

		if let Some(Order) = Normalize_SortOrder::Fn(Effective_SortOrder) {
			Pairs.append_pair("sortOrder", Order);
		}

		if !Category.trim().is_empty() {
			Pairs.append_pair("category", Category.trim());
		}
	}

	let Response =
		Client::Fn()?.get(Endpoint).send().await.map_err(|Error| {
			format!("gallery: search request failed: {Error}")
		})?;

	if !Response.status().is_success() {
		return Err(format!("gallery: search answered {}", Response.status()));
	}

	let Body:Value = Response
		.json()
		.await
		.map_err(|Error| format!("gallery: search body unreadable: {Error}"))?;

	let Entries = Body
		.get("extensions")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Preferred = Preferred_Platform::Fn(TargetPlatform);

	let mut Gallery:Vec<Value> = Entries
		.iter()
		.filter_map(|Entry| To_Extension::Fn(Entry, &Preferred, Options))
		.collect();

	if let Some(Key) = Client_Sort_Key::Fn(Effective_SortBy) {
		let Descending =
			!matches!(Normalize_SortOrder::Fn(Effective_SortOrder), Some("asc"));

		Gallery.sort_by(|Left, Right| {
			let Compared = Sort_Value::Fn(Left, Key).cmp(&Sort_Value::Fn(Right, Key));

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

use crate::ExtensionManagement::Gallery::Options::Query_Options;
use crate::ExtensionManagement::Gallery::Platform::Target::Preferred_Platform;
use crate::ExtensionManagement::Gallery::Sort::Client_Sort_Key;
use crate::ExtensionManagement::Gallery::Sort::Normalize_SortBy;
use crate::ExtensionManagement::Gallery::Sort::Normalize_SortOrder;
use crate::ExtensionManagement::Gallery::Sort::Sort_Value;
use crate::ExtensionManagement::Gallery::Transport::Client;
use crate::ExtensionManagement::Gallery::Version::Shape::To_Extension;
