//! # Providers::Acknowledge: accept a provider registration or unregistration
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Method>, <Params>, <Environment>) ->
//!   Response<GenericResponse>`: logs the provider method, its handle and its
//!   scheme/second argument when present, and replies `{ "success": true }`.
//! - Refuses nothing: every request is acknowledged.
//!
//! ## Limits
//!
//! - Does not persist provider state. The MainThread provider registries
//!   (URI handlers, decorations, content providers, task providers and
//!   file-system providers) are owned by the extension host/workbench side;
//!   Mountain has no generic registry for them yet.
//! - Does not validate the handle or the scheme.
//!
//! Because: the callers await an acknowledgement, and an honest ack is
//! preferable to a `-32601` for a method whose provider lives on the other
//! side of the bridge.

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Log the provider request and acknowledge it.
pub fn Fn(
	RequestID:u64,

	Method:&str,

	Params:Value,

	_Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Handle = super::super::Parameters::At(&Params, "handle", 0)
		.cloned()
		.unwrap_or(Value::Null);

	let Second = super::super::Parameters::Text(&Params, "scheme", 1);

	dev_log!(
		"cocoon",

		"[CocoonService] provider method '{}' handle={} second='{}'",

		Method,

		Handle,

		Second
	);

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
