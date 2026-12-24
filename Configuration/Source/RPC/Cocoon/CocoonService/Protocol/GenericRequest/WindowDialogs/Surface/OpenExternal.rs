//! # WindowDialogs::Surface::OpenExternal: hand a URL to the system
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://native/openExternal` with `{url}` and replies `{ "success":
//!   true }`.
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"native.openExternal: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `url` is read from a bare string, a `url` field, or the first positional
//!   URI; a missing value defaults to `""` (mechanism:
//!   `Parameters::Uri_Field::Fn`).
//! - Delivery only: does not validate the URL scheme or wait for the shell.

/// Emit `sky://native/openExternal` for the requested URL.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URL = super::super::super::Parameters::Uri_Field::Fn(&Params, "url", 0);

	match Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": URL }))
	{
		Ok(()) => {
			super::super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "success": true }),
			)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("native.openExternal: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
