//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Fetch_Asset_Text::Fn: Fetch_Asset_Text

/// Fetches one asset URL and returns its body text.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) async fn Fn(
	URL:&str,

	Method:&str,
) -> Result<String, String> {

	let Client = reqwest::Client::builder()
		.user_agent(format!("Land/{}", env!("CARGO_PKG_VERSION")))
		.connect_timeout(Duration::from_secs(10))
		.timeout(Duration::from_secs(30))
		.build()
		.map_err(|Error| {
			format!("extensionGallery:{Method}: client build failed: {Error}")
		})?;

	let Response = Client.get(URL).send().await.map_err(|Error| {
		format!("extensionGallery:{Method}: asset request failed: {Error}")
	})?;

	if !Response.status().is_success() {
		return Err(format!(
			"extensionGallery:{Method}: asset answered {} for {}",

			Response.status(),

			URL
		));
	}

	Response.text().await.map_err(|Error| {
		format!("extensionGallery:{Method}: asset unreadable: {Error}")
	})
}

use std::time::Duration;

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
