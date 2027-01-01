//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Client: Client

/// The one outbound HTTP client: one connection pool across gallery, update
/// and GitHub service calls.
pub(crate) fn Fn()

-> Result<&'static reqwest::Client, String> {

	Ready(Fn_Static.get())
}

/// The shared outbound HTTP client with redirect following disabled, for one
/// GitHub `redirect: 'manual'` request; same builder configuration as `Fn`.
pub(crate) fn NoRedirect()

-> Result<&'static reqwest::Client, String> {

	static Shared:OnceLock<reqwest::Client> = OnceLock::new();

	let _ = Shared.set(
		Configured()
			.redirect(reqwest::redirect::Policy::none())
			.build()
			.map_err(|Error| {
				format!("gallery: client build failed: {Error}")
			})?,
	);

	Ready(Shared.get())
}

/// Builds the one shared client configuration, cached on first call.
static Fn_Static:OnceLock<reqwest::Client> = OnceLock::new();

/// Populates `Fn_Static` on first use and returns the configured client.
fn Ready(Client:Option<&reqwest::Client>) -> Result<&'static reqwest::Client, String> {

	if let Some(Client) = Client {
		return Ok(Client);
	}

	let _ = Fn_Static.set(
		Configured().build().map_err(|Error| {
			format!("gallery: client build failed: {Error}")
		})?,
	);

	Fn_Static
		.get()
		.ok_or_else(|| String::from("gallery: client unavailable after build"))
}

/// The shared outbound client builder configuration for every transport client.
fn Configured() -> reqwest::ClientBuilder {

	reqwest::Client::builder()
		.user_agent(format!("Land/{}", env!("CARGO_PKG_VERSION")))
		.connect_timeout(Duration::from_secs(10))
		.timeout(Duration::from_secs(300))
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
