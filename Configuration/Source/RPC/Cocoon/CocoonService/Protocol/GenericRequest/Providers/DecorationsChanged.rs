//! # Providers::DecorationsChanged: forward a decoration change to Sky
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   accepts the MainThread `$onDidChange(handle, resources)` positional shape
//!   or the object shape `{handle, resources}`, emits
//!   `sky://decorations/changed` with `{handle, resources}`, and replies `{
//!   "success": true }`.
//! - `MUST` forward a `null` or absent resource list as JSON `null` so Sky
//!   refreshes every decoration for the provider (mechanism: `Parameters::At::Fn`
//!   defaulting to `Value::Null`).
//! - `MUST` emit through `LogSkyEmit` with `SkyEvent::Enum::DecorationsChanged`
//!   so the channel and payload size reach the `sky-emit` log and the generated
//!   `SkyChannels.ts` mirror keeps its provenance.
//! - Refuses nothing: the change is always acknowledged, even when the emit
//!   fails.
//!
//! ## Limits
//!
//! - Does not validate the resource list entries; they are forwarded verbatim.
//! - Does not wait for Sky to re-request decorations through
//!   `decorations.provide`; delivery only.
//! - Ignores the emit failure after logging it; the request is still
//!   acknowledged.
//! - Does not re-check `ApplicationState.Extension.ProviderRegistration` before
//!   emitting: ext-host handles are allocated per provider shape, so the shared
//!   `ProviderRegistration` map can hold another shape under the same numeric
//!   handle. Cocoon's `DecorationProviderEntries` and Sky's
//!   `IDecorationsService` provider own the decoration-provider set; the ext
//!   host only sends `$onDidChange` for a decoration handle it registered.
//! - Does not call an extHost method itself: `ExtHostDecorationsShape` exposes
//!   only `$provideDecorations`. The provider's `onDidChange` is the upstream
//!   trigger (`MainThreadDecorationsShape.$onDidChange`), and the extHost
//!   provider is queried again when Sky's refreshed `IDecorationsService`
//!   provider calls `decorations.provide`.

use Common::IPC::SkyEvent;
use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

/// Forward a decoration provider's change to Sky and acknowledge it.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Handle = super::super::Parameters::At::Fn(&Params, "handle", 0)
		.cloned()
		.unwrap_or(Value::Null);

	let Resources = super::super::Parameters::At::Fn(&Params, "resources", 1)
		.cloned()
		.unwrap_or(Value::Null);

	let Payload = json!({ "handle": &Handle, "resources": &Resources });

	if let Err(Error) = LogSkyEmit(
		&Environment.ApplicationHandle,
		SkyEvent::Enum::DecorationsChanged.AsStr(),
		Payload,
	) {
		dev_log!(
			"cocoon",
			"[CocoonService] decorations changed emit failed handle={} error={}",
			Handle,
			Error
		);
	}

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
