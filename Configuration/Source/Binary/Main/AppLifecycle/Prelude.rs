//! # LibraryMountain::Binary::Main::AppLifecycle::Prelude: setup preamble and localhost registration
//!
//! ## Contract
//!
//! - `Fn(LocalhostURL, Route)`: logs the setup start, emits the lifecycle
//!   `boot->setup` phase event, installs the DebugREPL watcher when the
//!   `DebugREPL` feature is on, logs the localhost URL and route description,
//!   and registers the localhost URL with Wind's service handlers.
//!
//! ## Limits
//!
//! - Does not initialise services or windows; the later leaves own those steps.
//!
//! Because: the setup log and localhost URL must be published before any
//! registration or window build reads them.

/// Runs the setup preamble and registers the localhost URL.
pub fn Fn(localhost_url:&str, Route:&crate::Route::Record::Struct) {

	dev_log!("lifecycle", "[Lifecycle] [Setup] Setup hook started.");

	crate::otel_event!(
		"mountain:lifecycle:phase",

		&[
			("lifecycle.phase", "setup"),

			("lifecycle.transition", "boot->setup")
		]
	);

	#[cfg(feature = "DebugREPL")]
	{
		crate::Binary::Host::DebugREPL::Watch::Fn("[lifecycle] setup");

		crate::Binary::Host::DebugREPL::Install::Fn();
	}

	dev_log!("lifecycle", "[Lifecycle] [Setup] LocalhostUrl={}", localhost_url);

	dev_log!(
		"lifecycle",

		"[Lifecycle] [Setup] {}",

		crate::Route::Describe::Fn(Route)
	);

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::LocalhostURL::Set::Fn(
		localhost_url.to_string(),
	);
}

use crate::dev_log;
