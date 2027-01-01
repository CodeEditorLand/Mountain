//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::TestsLifecycle: test-run notifications
//!
//! ## Contract
//!
//! - `Fn(<Method>, <Params>, <Environment>)`: maps `tests.controller_created`,
//!   `tests.run_started`, `tests.run_ended` and `tests.result` to
//!   `sky://tests/controller-created`, `sky://tests/run-started`,
//!   `sky://tests/run-ended` and `sky://tests/result`, emitting `Params`
//!   unchanged to `main`.
//! - `MUST` log and ignore any other method instead of emitting a channel Sky
//!   has no listener for (mechanism: `match` arm `Other`).
//!
//! ## Limits
//!
//! - Does not maintain test state; the Sky `ITestService` bridge owns it.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Forward a `tests.*` notification to its Sky channel.
pub fn Fn(Method:&str, Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		match Method {
			"tests.controller_created" => "sky://tests/controller-created",

			"tests.run_started" => "sky://tests/run-started",

			"tests.run_ended" => "sky://tests/run-ended",

			"tests.result" => "sky://tests/result",

			Other => {
				dev_log!(
					"grpc",

					"warn: [SkyEmit::TestsLifecycle] unknown tests method '{}'",

					Other
				);

				return;
			},
		},

		&Params,
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			match Method {
				"tests.controller_created" => "sky://tests/controller-created",

				"tests.run_started" => "sky://tests/run-started",

				"tests.run_ended" => "sky://tests/run-ended",

				"tests.result" => "sky://tests/result",

				Other => {
					dev_log!(
						"grpc",

						"warn: [SkyEmit::TestsLifecycle] unknown tests method '{}'",

						Other
					);

					return;
				},
			},

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
