//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge: production work builders and entry points
//!
//! ## Contract
//!
//! - `Enabled()` is the runtime activation gate: true only when
//!   `LAND_EXTENSION_INSTALL_PROACTOR` is `1`, `true`, `on` or `yes`
//!   (case-insensitive, trimmed). Unset or any other value keeps the legacy
//!   direct handlers.
//! - `Download_Work(Identifier, Version, TargetPlatform, Options)` builds a
//!   single-flight gallery download flight whose prepare handler calls the
//!   existing `Gallery::API::Download::Download_With_Options::Fn` unchanged;
//!   its `Ok(Value)` is returned as `Reply::Value(uri)` and its `Err(String)`
//!   as a prepare-stage `Failure` carrying the identical message.
//! - `Execute(work)` submits `work` to the process-wide `Runtime::Shared()`,
//!   awaits the ticket and maps the settled `Outcome` through
//!   `Outcome::Into_Result()`; a pre-admission refusal (`Err(outcome)`) maps
//!   the same way.
//! - `Download(...)` is `Execute(Download_Work(...))`, returning the same
//!   `Result<Value, String>` shape as the legacy direct call.
//!
//! ## Limits
//!
//! - The install work builder lives with the install handler
//!   (`ExtensionInstall::Fn::Proactor_Work`) because it reuses that module's
//!   private argument/signature helpers; this module only owns the download
//!   builder and the shared execute path.
//! - The first `Execute` call on a runtime initializes the process-wide
//!   proactor on the dedicated shared Tokio runtime; the gate is read by the
//!   callers before they build work.

use std::sync::Arc;

use serde_json::Value;

use super::{
	Key::{FlightKey, Kind, Options_Fingerprint},
	Outcome::{Failure, Stage},
	Runtime::Runtime,
	Work::{Box_Future, Prepare_Handler, Reply, Work},
};
use crate::ExtensionManagement::Gallery::{
	API::Download::Download_With_Options,
	Options::Query_Options,
};

/// Whether the runtime activation gate `LAND_EXTENSION_INSTALL_PROACTOR` is
/// enabled.
pub fn Enabled() -> bool { Runtime::Enabled() }

/// Submit `work` to the process-wide proactor and await its settled outcome
/// mapped to the legacy `Result<Value, String>` shape.
pub async fn Execute(work: Work) -> Result<Value, String> {
	let runtime = Runtime::Shared();

	let outcome = match runtime.Submit(work) {
		Ok(ticket) => ticket.Wait().await,

		Err(outcome) => outcome,
	};

	outcome.Into_Result()
}

/// Build the single-flight work for one gallery download.
pub fn Download_Work(
	identifier: &str,

	version: &str,

	target_platform: &str,

	options: &Query_Options::OptionsQuery_Options,
) -> Work {
	let key = FlightKey::Gallery(
		Kind::Download,
		identifier,
		version,
		target_platform,
		&Options_Fingerprint(options),
	);

	let identifier = identifier.to_string();

	let version = version.to_string();

	let target_platform = target_platform.to_string();

	let options = options.clone();

	Work::Download(key, {
		let Eliminated: Prepare_Handler = Arc::new(
			move |_attempt: u32| -> Box_Future<Result<Reply, Failure>> {
				let identifier = identifier.clone();

				let version = version.clone();

				let target_platform = target_platform.clone();

				let options = options.clone();

				Box::pin(async move {
					match Download_With_Options::Fn(
						&identifier,
						&version,
						&target_platform,
						&options,
					)
					.await
					{
						Ok(uri) => Ok(Reply::Value(uri)),

						Err(message) => {
							Err(Failure { stage: Stage::Preparing, message })
						},
					}
				})
			},
		);

		Eliminated
	})
}

/// Run one gallery download through the proactor with the legacy
/// `Result<Value, String>` shape.
pub async fn Download(
	identifier: &str,

	version: &str,

	target_platform: &str,

	options: &Query_Options::OptionsQuery_Options,
) -> Result<Value, String> {
	Execute(Download_Work(identifier, version, target_platform, options)).await
}
