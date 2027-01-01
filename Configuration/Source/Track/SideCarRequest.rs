//! # LibraryMountain::Track::SideCarRequest: sidecar request dispatcher
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(AppHandle<R>, Arc<ApplicationRunTime>, &str, String,
//!   Value) -> Result<Value, String>`: logs at `grpc-verbose`, creates the
//!   effect via `CreateEffectForRequest` and runs it with the runtime.
//! - Refuses a creation failure by logging it and returning `Err(String)`
//!   (mechanism: `match`/`Result`).
//! - Refuses an effect failure by propagating its `Err(String)` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not validate `SideCarIdentifier`; it is used only in the verbose log.
//! - Does not filter or rewrite `MethodName`.

/// The primary dispatcher for requests originating from a `Cocoon` sidecar via
/// gRPC. This routes RPC calls to the correct effect-based implementation.
///
/// # Errors
///
/// Returns the effect creation error or the executed effect's error string.
pub async fn Fn<R:Runtime>(
	ApplicationHandle:AppHandle<R>,

	RunTime:Arc<ApplicationRunTime>,

	SideCarIdentifier:&str,

	MethodName:String,

	Parameters:Value,
) -> Result<Value, String> {

	// Per-request dispatch line - fires for every FileSystem.ReadFile /
	// FileSystem.Stat / Configuration.Inspect round-trip from Cocoon. The
	// caller-side `[DEV:IPC] invoke:` and `done:` pair already carries the
	// method + timing (when not in the high-frequency skip list), so this
	// line adds nothing at the default log level. Route to `grpc-verbose`.
	dev_log!(
		"grpc-verbose",

		"[Track/SideCarRequest] Dispatching sidecar request from '{}': {}",

		SideCarIdentifier,

		MethodName
	);

	#[cfg(feature = "Telemetry")]
	let RPCStart = crate::Diagnostics::NowNano::Fn();

	let Outcome = match CreateEffectForRequest(
		&ApplicationHandle,

		&MethodName,

		Parameters,
	) {
		Ok(EffectFn) => EffectFn(RunTime).await,

		Err(Error) => {
			dev_log!(
				"grpc",

				"error: [Track/SideCarRequest] Failed to create effect for \
				 sidecar method '{}': {}",
				MethodName,

				Error
			);

			Err(Error)
		},
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::MountainRPCHandler.ID(),

		RPCStart,

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::RPCSideCar,

				SideCarIdentifier
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::RPCMethod,

				MethodName.as_str()
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::RPCOutcome,

				if Outcome.is_ok() { "ok" } else { "err" }
			),
		]
	);

	Outcome
}

use std::sync::Arc;

use serde_json::Value;

use tauri::{AppHandle, Runtime};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Fn as CreateEffectForRequest,
	dev_log,
};
