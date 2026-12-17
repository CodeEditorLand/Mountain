//! # Mountain::RPC::CocoonService::TreeView::RegisterTreeViewProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-contributed tree-view provider in `ApplicationState`
//! (×31 hash of `view_id`, selector `{viewId}`, type `TreeView`) and notifies
//! Sky via the coalesced `EnqueueTreeViewEmit` batcher.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use serde_json::json;
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterTreeViewProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::{CocoonServiceImpl, TreeView::EnqueueTreeViewEmit},
	dev_log,
};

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
		Handle,

		ProviderType:ProviderType::Enum::TreeView,

		Selector:json!([{ "viewId": Request.view_id }]),

		SideCarIdentifier:"cocoon-main".to_string(),

		ExtensionIdentifier:json!(Request.extension_id),

		Options:Some(json!({ "viewId": Request.view_id })),
	};

	Service
		.environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	EnqueueTreeViewEmit::Fn(
		&Service.environment.ApplicationHandle,
		json!({ "viewId": Request.view_id, "extensionId": Request.extension_id }),
	);

	Ok(Response::new(Empty {}))
}
