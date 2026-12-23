//! # LibraryMountain::RPC::CocoonService::TreeView::RegisterTreeViewProvider: registers a tree-view provider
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: derives a
//!   handle from `Request.view_id` with a wrapping x31 byte fold, registers a
//!   `ProviderRegistrationDTO` of type `TreeView` with selector `{viewId}` and
//!   sidecar `"cocoon-main"`, enqueues a `sky://tree-view/create` emit through
//!   `EnqueueTreeViewEmit` and returns `Empty`.
//! - `MUST` send `{extensionId, viewId}` in the enqueued emit (mechanism:
//!   `json!` payload).
//!
//! ## Limits
//!
//! - Does not check for an existing registration or handle collision.
//! - Does not validate `Request.extension_id` or `Request.view_id`.
//! - Does not wait for the coalesced emit to flush.
use serde_json::json;
use tonic::{Response, Status};
use Common::LanguageFeature::DTO::ProviderType;
use Vine::Generated::{Empty, RegisterTreeViewProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::{CocoonServiceImpl, TreeView::EnqueueTreeViewEmit},
	dev_log,
};

/// Registers a tree-view provider keyed by the x31 hash of `Request.view_id`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterTreeViewProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering tree view provider: {}",
		Request.view_id
	);

	let Handle = Request
		.view_id
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

	let DTO = ProviderRegistrationDTO {
		ExtensionIdentifier:json!(Request.extension_id),

		Handle,

		Options:Some(json!({ "viewId": Request.view_id })),

		ProviderType:ProviderType::Enum::TreeView,

		Selector:json!([{ "viewId": Request.view_id }]),

		SideCarIdentifier:"cocoon-main".to_string(),
	};

	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	EnqueueTreeViewEmit::Fn(
		&Service.Environment.ApplicationHandle,
		json!({ "extensionId": Request.extension_id, "viewId": Request.view_id }),
	);

	Ok(Response::new(Empty {}))
}
