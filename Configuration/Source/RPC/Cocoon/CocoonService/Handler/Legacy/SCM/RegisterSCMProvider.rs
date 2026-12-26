//! # LibraryMountain::RPC::Cocoon::CocoonService::SCM::RegisterSCMProvider: SCM provider registration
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: registers a
//!   `ProviderType::Enum::SourceControl` provider for `Request.scm_id` (handle
//!   is the 31-multiplier hash of `scm_id`, selector `[{"scmId": <scm_id>}]`,
//!   options `{"scmId": <scm_id>}`, sidecar `"cocoon-main"`), then calls
//!   `Environment.CreateSourceControl` with `{extensionId, handle, id, label,
//!   rootUri: null}` and replies `Empty`.
//! - Refuses `CreateSourceControl` failures by logging a warning and emitting
//!   `sky://scm/register` with `{extensionId, scmId}` (mechanism: `match` on
//!   the `Result`); still returns `Empty`.
//!
//! ## Limits
//!
//! - Does not report trait or emission failure to the caller; gRPC always sees
//!   `Ok(Empty)`.
//! - Does not validate `Request.scm_id`; an empty id hashes to handle 0.
//! - Does not deduplicate providers.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Registers an SCM provider in `ApplicationState` and materialises it through
/// `CreateSourceControl`, falling back to a Sky event on failure.
pub async fn Fn(
	Service:&Struct,

	Request:RegisterScmProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering SCM provider: {}",
		Request.scm_id
	);

	let Handle = Request
		.scm_id
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

	let DTO = ProviderRegistrationDTO {
		ExtensionIdentifier:json!(Request.extension_id),

		Handle,

		Options:Some(json!({ "scmId": Request.scm_id })),

		ProviderType:ProviderType::Enum::SourceControl,

		Selector:json!([{ "scmId": Request.scm_id }]),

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

	match Service
		.Environment
		.CreateSourceControl(json!({
			"extensionId": Request.extension_id,
			"handle": Handle,
			"id": Request.scm_id,
			"label": Request.scm_id,
			"rootUri": null,
		}))
		.await
	{
		Ok(_) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] CreateSourceControl trait failed ({}); \
				 falling back to Sky emit",
				Error
			);

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&Service.Environment.ApplicationHandle,
				"sky://scm/register",
				json!({ "extensionId": Request.extension_id, "scmId": Request.scm_id }),
			);
		},
	}

	Ok(Response::new(Empty {}))
}

use serde_json::json;
use tonic::{Response, Status};
use Common::{
	LanguageFeature::DTO::ProviderType,
	SourceControlManagement::Provider::Trait,
};
use Vine::Generated::{Empty, RegisterScmProviderRequest};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	RPC::CocoonService::Struct,
	dev_log,
};
