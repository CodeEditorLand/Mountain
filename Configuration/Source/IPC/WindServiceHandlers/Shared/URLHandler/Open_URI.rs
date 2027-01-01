//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLHandler::Open_URI::Fn: Open_URI

/// Opens `URI` with the platform opener when its scheme passes the shared
/// `Common::URI::Scheme::Capability::OpenExternal` policy; refuses empty,
/// scheme-less and disallowed URIs.
pub(super) fn Fn(URI:&str) -> Result<bool, String> {

	let Scheme = URI.splitn(2, ':').next().unwrap_or("").to_lowercase();

	if URI.is_empty()

		|| Scheme.is_empty()

		|| !URI.contains(':')

		|| !Common::URI::Scheme::Capability::OpenExternal(&Scheme)

	{
		return Ok(false);
	}

	dev_log!("lifecycle", "urlHandler.open: {}", URI);

	super::super::PlatformOpener::Open_Detached::Fn(URI).map(|_| true)
}

use serde_json::{Value, json};

use crate::dev_log;
