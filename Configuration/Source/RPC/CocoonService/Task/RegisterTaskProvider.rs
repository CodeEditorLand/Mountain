//! # LibraryMountain::RPC::CocoonService::Task::RegisterTaskProvider: registers a task provider
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: looks up
//!   the real extHost handle already stored for `Request.r#type` in
//!   `ApplicationState.Feature.Tasks.TaskProviders`; when none exists, derives
//!   a fallback handle from `Request.r#type` with a wrapping x31 byte fold.
//!   Registers a `ProviderRegistrationDTO` of type `Task` under that handle
//!   and returns `Empty`.
//! - `MUST` use `"cocoon-main"` as `SideCarIdentifier` and the wildcard
//!   language selector.
//!
//! ## Limits
//!
//! - Does not check for an existing `ProviderRegistration` entry or handle
//!   collision.
//! - A derived fallback handle is not written to `TaskProviders`; without an
//!   extHost handle the reverse `$provideTasks` path cannot address a provider.
//! - Does not validate `Request.extension_id` or `Request.r#type`.
//! - Always returns `Ok`.
use serde_json::json;
use tonic::{Response, Status};
use Common::LanguageFeature::DTO::ProviderType;
use Vine::Generated::{Empty, RegisterTaskProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Registers a task provider keyed by the x31 hash of `Request.r#type`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterTaskProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering Task Provider: type={}",
		Request.r#type
	);

	let RealHandle = Service
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.ProviderHandleForType(&Request.r#type);

	let Handle = RealHandle.unwrap_or_else(|| {
		Request
			.r#type
			.as_bytes()
			.iter()
			.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32))
	});

	if RealHandle.is_none() {
		dev_log!(
			"cocoon",
			"warn: [CocoonService] Task provider type='{}' has no extHost \
			 handle; using derived handle={} for ProviderRegistration only",
			Request.r#type,
			Handle
		);
	}

	let DTO = ProviderRegistrationDTO {
		ExtensionIdentifier:json!(Request.extension_id),

		Handle,

		Options:Some(json!({ "type": Request.r#type })),

		ProviderType:ProviderType::Enum::Task,

		Selector:json!([{ "language": "*" }]),

		SideCarIdentifier:"cocoon-main".to_string(),
	};

	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	Ok(Response::new(Empty {}))
}
