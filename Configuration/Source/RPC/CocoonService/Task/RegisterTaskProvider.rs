//! # LibraryMountain::RPC::CocoonService::Task::RegisterTaskProvider: registers a task provider
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: derives a
//!   handle from `Request.r#type` with a wrapping x31 byte fold, registers a
//!   `ProviderRegistrationDTO` of type `Task` under that handle and returns
//!   `Empty`.
//! - `MUST` use `"cocoon-main"` as `SideCarIdentifier` and the wildcard
//!   language selector.
//!
//! ## Limits
//!
//! - Does not check for an existing registration or handle collision.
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

	let Handle = Request
		.r#type
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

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
