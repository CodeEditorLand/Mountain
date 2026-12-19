//! # Mountain::Binary::Build::PostHogPlugin::Initialize: PostHog client startup
//!
//! ## Contract
//!
//! - `Fn()`: when capture is allowed, builds the PostHog client from the baked
//!   `APIKey` and `Host`, stores it in `Client::Instance`, logs, and emits
//!   `land:mountain:session:start` with `pid`, `os` and `arch`.
//! - Refuses capture when `CaptureAllowed::Fn()` is false (mechanism: early
//!   `if` return) and invalid client options (mechanism: `let Ok(...) else`
//!   logs a warning and returns).
//!
//! ## Limits
//!
//! - Ignores the result of `Client::Instance.set`; a later call rebuilds a
//!   client, discards it, and still emits `session:start` again.
//! - Leaks the formatted pid string with `Box::leak` on every call.
//! - Does not wait for event delivery.

use crate::{
	Binary::Build::PostHogPlugin::{
		CaptureAllowed,
		CaptureEvent,
		Client,
		Constants,
	},
	dev_log,
};

/// Initializes the global PostHog client and emits the session-start event.
pub async fn Fn() {
	if !CaptureAllowed::Fn() {
		return;
	}

	let Ok(Options) = posthog_rs::ClientOptionsBuilder::default()
		.api_key(Constants::APIKey::Const.to_string())
		.host(Constants::Host::Const.to_string())
		.build()
	else {
		dev_log!("lifecycle", "warn: [PostHog] client options invalid");

		return;
	};

	let PostHogClient = posthog_rs::client(Options).await;

	let _ = Client::Instance.set(PostHogClient);

	dev_log!(
		"lifecycle",
		"[PostHog] Initialized (host={}, debug mode)",
		Constants::Host::Const
	);

	CaptureEvent::Fn(
		"land:mountain:session:start",
		Some(vec![
			(
				"pid",
				Box::leak(format!("{}", std::process::id()).into_boxed_str()),
			),
			("os", std::env::consts::OS),
			("arch", std::env::consts::ARCH),
		]),
	);
}
