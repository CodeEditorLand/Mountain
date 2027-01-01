//! # LibraryMountain::Binary::Initialize::StateBuild::BuildWithConfig: configured state build
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Config>) -> Result<ApplicationState, String>`:
//!   optionally validates capabilities (strict mode), creates
//!   `ApplicationState::default()` and emits `Telemetry` spans/events when the
//!   `Telemetry` feature is enabled; logs the config when `verbose_logging` is
//!   set.
//!
//! ## Limits
//!
//! - Validation failures are currently unreachable; `enable_snapshots` is not
//!   read.

/// Build application state with an explicit configuration.
///
/// Optionally validates capabilities, creates `ApplicationState::default()` and
/// emits a `Telemetry` span when the `Telemetry` feature is enabled.
///
/// # Errors
///
/// Returns `Err("Capability validation failed: ...")` when strict validation
/// returns an error (currently unreachable).
pub fn Fn(
	Environment:MountainEnvironment,

	config:StateBuildConfig,
) -> Result<ApplicationState, String> {

	#[cfg(feature = "Telemetry")]
	let BuildStart = crate::Diagnostics::NowNano::Fn();

	#[cfg(feature = "Telemetry")]
	let mut Validation = "none";

	dev_log!("lifecycle", "[StateBuild] Initializing application state");

	if config.verbose_logging {
		dev_log!("lifecycle", "[StateBuild] Config: {:?}", config);
	}

	// Validate required capabilities if strict mode enabled
	if config.strict_validation {
		#[cfg(feature = "Telemetry")]
		{
			Validation = "strict";
		}

		match ValidateCapabilities::Fn(&Environment) {
			Err(err) => {
				dev_log!(
					"lifecycle",

					"error: [StateBuild] Capability validation failed: {}",

					err
				);

				crate::otel_event!(
					Common::Generated::TelemetrySchema::Event::LifecycleStateBuildError.ID(),

					&[
						(
							Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

							"state_build"
						),

						(
							Common::Generated::TelemetrySchema::OTelAttributes::Error,

							err.as_str()
						)
					]
				);

				return Err(format!("Capability validation failed: {}", err));
			},

			Ok(_) => {},
		}

		dev_log!(
			"lifecycle",

			"[StateBuild] All required capabilities validated"
		);
	}

	// Create state with injected capabilities
	let state = ApplicationState::default();

	crate::otel_event!(
		Common::Generated::TelemetrySchema::Event::LifecycleStateInitialized
			.ID(),

		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

			"state_build"
		)]
	);

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::LifecycleStateBuild.ID(),

		BuildStart,

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

				"state_build"
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::Validation,

				Validation
			)
		]
	);

	dev_log!(
		"lifecycle",

		"[StateBuild] Application state initialized successfully"
	);

	Ok(state)
}

use super::{
	StateBuildConfig::StateBuildConfiguration as StateBuildConfig,
	ValidateCapabilities,
};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};
