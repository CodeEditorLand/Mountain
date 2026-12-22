//! # Providers::DecorationsChanged: acknowledge a decoration change
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   accepts the MainThread `$onDidChange(handle, resources)` positional shape
//!   or the object shape `{handle, resources}`, logs the change, and replies
//!   `{ "success": true }`.
//! - Refuses nothing: the change is always acknowledged.
//!
//! ## Limits
//!
//! - Does not broadcast a `sky://decorations/changed` event: Sky has no such
//!   channel in `SkyChannels.ts` today (only the decoration-type channels
//!   `sky://decoration/*`), so an emit would have no listener.
//! - Does not validate the handle or the resource list.

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Log the decoration change and acknowledge it.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	_Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Handle = super::super::Parameters::At(&Params, "handle", 0)
		.cloned()
		.unwrap_or(Value::Null);

	let Resources = super::super::Parameters::At(&Params, "resources", 1)
		.cloned()
		.unwrap_or(Value::Null);

	dev_log!(
		"cocoon",

		"[CocoonService] decorations changed handle={} resources={}",

		Handle,

		Resources
	);

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
