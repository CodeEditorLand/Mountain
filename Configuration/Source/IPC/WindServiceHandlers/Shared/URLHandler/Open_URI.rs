//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLHandler::Open_URI::Fn: Open_URI
//!

/// Opens `URI` with the platform opener; refuses empty and `file://` URIs.
pub(super) fn Fn(URI:&str) -> Result<bool, String> {
	let Scheme = URI.splitn(2, ':').next().unwrap_or("").to_lowercase();

	if URI.is_empty() || Scheme.is_empty() || Scheme == "file" {
		return Ok(false);
	}

	dev_log!("lifecycle", "urlHandler.open: {}", URI);

	super::super::PlatformOpener::Open_Detached::Fn(URI).map(|_| true)
}

use serde_json::{Value, json};

use crate::dev_log;
