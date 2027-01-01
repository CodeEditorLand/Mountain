//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Published_SHA256: Published_SHA256

/// The published SHA-256 digest for the **selected** VSIX: an inline digest in
/// the metadata when present, otherwise the digest text served by the digest
/// URL that belongs to `Selected_URL`.
///
/// Open VSX's generic detail body lists the universal asset under
/// `files.download`/`files.sha256` while a host request selects a platform
/// asset from `downloads.<platform>`. Checking that platform VSIX against the
/// universal digest would always fail, so when the selected URL differs from
/// `files.download` the digest URL is derived beside the selected asset
/// (`<asset>.vsix` -> `<asset>.sha256`). Returns `None` when no digest is
/// published or the digest endpoint cannot be read; a missing digest does not
/// block the install.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Meta:&Value,

	Selected_URL:&str,
) -> Option<String> {

	let Files = Meta.get("files");

	let Files_Download = Files
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.map(str::trim)
		.unwrap_or("");

	// An inline digest describes `files.download`; only trust it when that is
	// the asset the caller selected (or the body names no files.download).
	if Files_Download.is_empty() || Files_Download == Selected_URL {
		if let Some(Digest) = Expected_SHA256::Fn(Meta) {
			return Some(Digest);
		}
	}

	let Digest_URL = match Files_Download == Selected_URL {
		true => {
			Files
				.and_then(|Files| Files.get("sha256"))
				.and_then(Value::as_str)
				.map(str::trim)
				.filter(|Each| {
					Each.starts_with("https://") || Each.starts_with("http://")
				})
				.map(str::to_string)
		},

		false => {
			Selected_URL
				.strip_suffix(".vsix")
				.map(|Base| format!("{Base}.sha256"))
				.filter(|Each| {
					Each.starts_with("https://") || Each.starts_with("http://")
				})
		},
	}?;

	let Response = match Send_With_Retry::Fn(&Digest_URL).await {
		Ok(Response) => Response,

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: gallery: published SHA-256 unavailable at {}: {}",

				Digest_URL,

				Error
			);

			return None;
		},
	};

	if !Response.status().is_success() {
		dev_log!(
			"extensions",

			"warn: gallery: published SHA-256 at {} answered {}",

			Digest_URL,

			Response.status()
		);

		return None;
	}

	let Text = Response.text().await.ok()?;

	for Token in Text.split_whitespace() {
		let Token =
			Token.trim_matches(|Character:char| !Character.is_ascii_hexdigit());

		if Is_SHA256_Hex::Fn(Token) {
			return Some(Token.to_string());
		}
	}

	None
}

use serde_json::Value;

use crate::{
	ExtensionManagement::Gallery::{
		API::Download::{Expected_SHA256, Is_SHA256_Hex},
		Transport::Send_With_Retry,
	},
	dev_log,
};
