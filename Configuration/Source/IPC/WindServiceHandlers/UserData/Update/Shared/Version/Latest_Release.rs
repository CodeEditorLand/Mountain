//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Version::Latest_Release::Fn: Latest_Release

/// The newest published release: `{ tag, url, publishedAt, assets }`, where
/// each asset is `{ name, url, size }`.
///
/// # Errors
///
/// Returns `Err(String)` when the HTTP client cannot be built, the feed is
/// unreachable, answers a non-success status, or returns a body without
/// `tag_name`.
pub async fn Fn() -> Result<Value, String> {

	let Response = reqwest::Client::builder()
		.user_agent(format!(
			"Land/{}",

			super::super::Contract::Current_Version::Fn()
		))
		.build()
		.map_err(|Error| format!("update: client build failed: {Error}"))?
		.get(super::super::Contract::Feed::Const)
		.send()
		.await
		.map_err(|Error| {
			format!("update: release feed unreachable: {Error}")
		})?;

	if !Response.status().is_success() {
		return Err(format!(
			"update: release feed answered {}",

			Response.status()
		));
	}

	let Body:Value = Response
		.json()
		.await
		.map_err(|Error| format!("update: release body unreadable: {Error}"))?;

	let Tag = Body
		.get("tag_name")
		.and_then(Value::as_str)
		.ok_or_else(|| String::from("update: release body has no tag_name"))?;

	let URL = Body.get("html_url").and_then(Value::as_str).unwrap_or("");

	let Published =
		Body.get("published_at").and_then(Value::as_str).unwrap_or("");

	let Assets:Vec<Value> = Body
		.get("assets")
		.and_then(Value::as_array)
		.map(|List| {
			List.iter()
				.filter_map(|Each| {
					let Name = Each.get("name")?.as_str()?;

					let URL = Each.get("browser_download_url")?.as_str()?;

					Some(serde_json::json!({
						"name": Name,
						"size": Each.get("size").and_then(Value::as_u64).unwrap_or(0),
						"url": URL,
					}))
				})
				.collect()
		})
		.unwrap_or_default();

	Ok(serde_json::json!({
		"assets": Assets,
		"publishedAt": Published,
		"tag": Tag,
		"url": URL,
	}))
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;
