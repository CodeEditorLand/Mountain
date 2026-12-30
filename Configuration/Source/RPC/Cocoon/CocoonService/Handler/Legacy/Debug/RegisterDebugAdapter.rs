//! # LibraryMountain::RPC::Cocoon::CocoonService::Debug::RegisterDebugAdapter: register a debug adapter
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: registers a
//!   `DebugAdapter` provider in `ApplicationState` keyed by the wrapping
//!   31-hash of `debug_type`, with selector `[{ "debugType": <debugType> }]`,
//!   type `DebugAdapter` and sidecar `cocoon-main`; records the same handle as
//!   a debug adapter descriptor factory through `Common::Debug::Trait` so
//!   `StartDebugging` resolves this sidecar; then emits `sky://debug/register`.
//! - `MUST` derive `Handle` by folding the `debug_type` bytes with
//!   `Acc.wrapping_mul(31).wrapping_add(byte)`.
//! - `MUST NOT` fail on an emit error: the result is discarded (`let _ =`) and
//!   `Ok(Empty)` is returned.
//!
//! ## Limits
//!
//! - Does not report registration or emission failures: `RegisterProvider`
//!   returns `()`, a factory-registration error is logged, and the emit error
//!   is ignored.
//! - Does not validate `debug_type` or `extension_id`; empty values are
//!   registered as given.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Registers a debug adapter provider and emits `sky://debug/register`.
///
/// # Errors
///
/// Never returns `Err`: the handler returns `Ok(Response<Empty>)` on every
/// path.
pub async fn Fn(
	Service:&Struct,

	Request:RegisterDebugAdapterRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering debug adapter: {}",
		Request.debug_type
	);

	let Handle = Request
		.debug_type
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

	let DTO = ProviderRegistrationDTO {
		ExtensionIdentifier:json!(Request.extension_id),

		Handle,

		Options:Some(json!({ "debugType": Request.debug_type })),

		ProviderType:ProviderType::Enum::DebugAdapter,

		Selector:json!([{ "debugType": Request.debug_type }]),

		SideCarIdentifier:"cocoon-main".to_string(),
	};

	#[cfg(not(feature = "ReactorExtensionState"))]
	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	#[cfg(feature = "ReactorExtensionState")]
	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO)
		.await;

	// Mirror the handle into the debug adapter descriptor factory registry:
	// `DebugProvider::StartDebugging` reads this map to decide which sidecar
	// owns `$createDebugAdapterDescriptor` for the debug type.
	match Service
		.Environment
		.RegisterDebugAdapterDescriptorFactory(
			Request.debug_type.clone(),
			Handle,
			"cocoon-main".to_string(),
		)
		.await
	{
		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] debug adapter descriptor factory \
				 registration failed for {}: {}",
				Request.debug_type,
				Error
			);
		},

		Ok(_) => {},
	}

	// swallow-policy: justified: fire-and-forget renderer emit; transport
	// closed is an expected failure
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,
		"sky://debug/register",
		json!({ "debugType": Request.debug_type, "extensionId": Request.extension_id }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;
use tonic::{Response, Status};
use Common::{Debug::Trait as _, LanguageFeature::DTO::ProviderType};
use Vine::Generated::{Empty, RegisterDebugAdapterRequest};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	RPC::CocoonService::Struct,
	dev_log,
};
