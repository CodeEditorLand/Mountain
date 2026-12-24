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
//! - Does not persist provider state itself. Mountain now keeps two provider
//!   registries on this side of the bridge: decoration and text-document
//!   content handles are stored by the `ProviderBoundary` route through
//!   `GenericNotification::LanguageProviders::Dispatch::HandleProviderBoundary`
//!   (which also routes the legacy `register_*` notification spellings), and
//!   file-system providers are recorded/removed by the dedicated
//!   `RegisterFileSystemProvider` / `UnregisterFileSystemProvider` routes in
//!   `Environment::FileSystemProvider::Registry`; task provider handles are
//!   stored by the `TaskProvider` route in `ApplicationState.Feature.Tasks`.
//!   This handler remains the state-free acknowledgement for the remaining
//!   provider boundaries (URI handlers and other MainThread shapes), whose
//!   registries live on the extension-host/workbench side.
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
	let Handle = super::super::Parameters::At::Fn(&Params, "handle", 0)
		.cloned()
		.unwrap_or(Value::Null);

	let Second = super::super::Parameters::Text::Fn(&Params, "scheme", 1);

	dev_log!(
		"cocoon",
		"[CocoonService] provider method '{}' handle={} second='{}'",
		Method,
		Handle,
		Second
	);

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
