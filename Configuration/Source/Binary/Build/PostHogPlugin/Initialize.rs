//! # Mountain::Binary::Build::PostHogPlugin::Initialize
//!
//! ## What this is
//!
//! Brings up the global PostHog client (`ClientOptionsBuilder` with baked API
//! key and host) and emits `land:mountain:session:start` with pid/os/arch;
//! re-entrancy is safe because `OnceLock::set` returns `Err` on later calls.
//!
//! ## What it refuses
//!
//! - Capture disallowed or invalid client options: logs a warning and returns.

use crate::{
	Binary::Build::PostHogPlugin::{
		CaptureAllowed,
		CaptureEvent,
		Client,
		Constants,
	},
	dev_log,
};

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
