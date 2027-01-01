//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Passthrough: Track fallback
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Method>, <Params>, <Environment>) ->
//!   Response<GenericResponse>`: dispatches a method that is not in the
//!   explicit `Dispatcher::Routes` table through `Track::SideCarRequest::Fn`
//!   with sidecar `"cocoon-main"`, using the managed `Arc<ApplicationRunTime>`
//!   from `Environment.ApplicationHandle` state, and returns the effect's JSON
//!   result through `FileSystem::Ok::Fn`.
//! - `MUST` forward `Method` to the Track call unchanged; SCM provider state is
//!   owned by the stock renderer `MainThreadSCM`, so no Mountain-side SCM
//!   method normalisation remains.
//! - Refuses an absent managed runtime with `-32000` naming the method.
//! - Refuses a Track `"Unknown method: ..."` failure with `-32601` and `"Method
//!   '<method>' not found"` so Relay can treat it as an unknown method; any
//!   other Track failure becomes `-32000` with the Track error text.
//! - `MUST` never return a silent `null` for a failed dispatch (mechanism:
//!   `match` on the Track `Result`).
//!
//! ## Limits
//!
//! - Only reaches methods claimed by `EffectClaims`; an unclaimed method is
//!   reported as unknown even if some domain could theoretically handle it.
//! - Does not take a cancellation token itself: the caller
//!   (`GenericRequest::Dispatcher`) registers the request id and races this
//!   future against `CancelOperation`, dropping it on cancel.

/// Dispatch one generic request through the Track effect router.
pub async fn Fn(
	RequestID:u64,

	Method:&str,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let RunTime:Arc<ApplicationRunTime> = match Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()

	{
		Some(State) => State.inner().clone(),

		None => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] Passthrough unavailable for '{}': \
				 ApplicationRunTime is not managed",
				Method
			);

			return super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!(
					"Passthrough: ApplicationRunTime not available for method \
					 '{}'",
					Method
				),
			);
		},
	};

	let Track_MethodName = Method.to_string();

	dev_log!(
		"cocoon",

		"[CocoonService] Passthrough '{}' -> Track '{}'",

		Method,

		Track_MethodName
	);

	match crate::Track::SideCarRequest::Fn(
		Environment.ApplicationHandle.clone(),

		RunTime,

		"cocoon-main",

		Track_MethodName,

		Params,
	)
	.await
	{
		Ok(Result) => super::FileSystem::Ok::Fn(RequestID, &Result),

		Err(Error) => {
			match Error.starts_with("Unknown method:") {
				true => {
					super::FileSystem::Err::Fn(
						RequestID,

						-32601,

						format!("Method '{}' not found", Method),
					)
				},

				false => super::FileSystem::Err::Fn(RequestID, -32000, Error),
			}
		},
	}
}

use std::sync::Arc;

use serde_json::Value;

use tauri::Manager;

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
