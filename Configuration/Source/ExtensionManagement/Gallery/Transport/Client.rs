//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Client: Client

/// The one outbound HTTP client: one connection pool across gallery, update
/// and GitHub service calls.
pub(crate) fn Fn()
-> Result<&'static reqwest::Client, String> {
	static Shared:OnceLock<reqwest::Client> = OnceLock::new();

	if let Some(Ready) = Shared.get() {
		return Ok(Ready);
	}

	let _ = Shared.set(
		reqwest::Client::builder()
			.user_agent(format!("Land/{}", env!("CARGO_PKG_VERSION")))
			.connect_timeout(Duration::from_secs(10))
			.timeout(Duration::from_secs(300))
			.build()
			.map_err(|Error| {
				format!("gallery: client build failed: {Error}")
			})?,
	);

	Shared
		.get()
		.ok_or_else(|| String::from("gallery: client unavailable after build"))
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
