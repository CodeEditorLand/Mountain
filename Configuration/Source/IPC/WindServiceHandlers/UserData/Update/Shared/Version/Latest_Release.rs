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
	let Response = M!((reqwest::Client::builder()
		.user_agent(format!(
			"Land/{}",

			super::super::Contract::Current_Version::Fn()
		))
		.connect_timeout(Duration::from_secs(10))
		.timeout(Duration::from_secs(30))
		.build()) |> Context("update: client build failed"))?
	.get(super::super::Contract::Feed::Const)
	.send()
	.await
	.map_err(|Error| format!("update: release feed unreachable: {Error}"))?;

	if !Response.status().is_success() {
		return Err(format!(
			"update: release feed answered {}",
			Response.status()
		));
	}

	let Body:Value = M!((Response
		.json()
		.await) |> Context("update: release body unreadable"))?;

	let Tag = M!(Body |> Key("tag_name") |> Texted)
		.ok_or_else(|| String::from("update: release body has no tag_name"))?;

	let URL = M!(Texted(Body, "html_url", ""));

	let Published = M!(Texted(Body, "published_at", ""));

	let Assets:Vec<Value> = M!(Body |> Key("assets") |> Listed)
		.map(|List| {
			List.iter()
				.filter_map(|Each| {
					let Name = M!(Each |> Key("name") |> Texted)?;

					let URL =
						M!(Each |> Key("browser_download_url") |> Texted)?;

					Some(serde_json::json!({
						"name": Name,
						"size": M!(Numbered(Each, "size", 0)),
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
	time::Duration,
};

use serde_json::Value;
use sha2::Digest;
