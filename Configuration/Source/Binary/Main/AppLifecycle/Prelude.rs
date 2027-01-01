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
pub fn Fn(localhost_url: &str, Route: &crate::Route::Record::RouteRecordRow) {
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Lifecycle] [Setup] Setup hook started.";
		"step" => "setup-started"
	);

	crate::otel_event!(
		Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

				"setup"
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,

				"boot->setup"
			)
		]
	);

	#[cfg(feature = "DebugREPL")]
	{
		crate::Binary::Host::DebugREPL::Watch::Fn("[lifecycle] setup");

		crate::Binary::Host::DebugREPL::Install::Fn();
	}

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Lifecycle] [Setup] LocalhostURL={}",

		localhost_url;
		"step" => "localhost-url"
	);

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainLifecycleStartupTrace,

		"[Lifecycle] [Setup] {}",

		crate::Route::Describe::Fn(Route);
		"step" => "route-described"
	);

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::LocalhostURL::Set::Fn(
		localhost_url.to_string(),
	);
}
