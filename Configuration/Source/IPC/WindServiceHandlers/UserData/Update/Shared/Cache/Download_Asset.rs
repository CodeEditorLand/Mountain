//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Cache::Download_Asset::Fn: Download_Asset

/// Fetch `URL` into the cache directory under `Name`, returning the file path.
///
/// The bytes are fetched whole before anything is written; the file name is
/// the last `/` segment of `Name` with spaces replaced by `-`.
///
/// # Errors
///
/// Returns `Err(String)` when the cache directory cannot be created, the HTTP
/// client cannot be built, the download fails or its body is unreadable, or
/// the write fails.
pub async fn Fn(Name:&str, URL:&str) -> Result<PathBuf, String> {
	let SafeName = Name.rsplit('/').next().unwrap_or(Name).replace(' ', "-");

	let Directory = super::Cache_Directory::Fn();

	tokio::fs::create_dir_all(&Directory).await.map_err(|Error| {
		format!(
			"update: cache directory {} unavailable: {Error}",
			Directory.display()
		)
	})?;

	let Target = Directory.join(&SafeName);

	let Response = M!((reqwest::Client::builder()
		.user_agent(format!(
			"Land/{}",

			super::super::Contract::Current_Version::Fn()
		))
		.connect_timeout(Duration::from_secs(10))
		.timeout(Duration::from_secs(300))
		.build()) |> Context("update: client build failed"))?
	.get(URL)
	.send()
	.await
	.map_err(|Error| format!("update: asset download failed: {Error}"))?;

	if !Response.status().is_success() {
		return Err(format!(
			"update: asset download answered {}",
			Response.status()
		));
	}

	tokio::fs::write(
		&Target,
		&Response.bytes().await.map_err(|Error| {
			format!("update: asset body unreadable: {Error}")
		})?,
	)
	.await
	.map_err(|Error| {
		format!("update: writing {} failed: {Error}", Target.display())
	})?;

	Ok(Target)
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
	time::Duration,
};

use serde_json::Value;
use sha2::Digest;
