//! # Mountain::RPC::CocoonService::Task::RegisterTaskProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-contributed task provider in `ApplicationState`; the gRPC
//! proto carries no handle, so the task `type` string is hashed (×31 fold) for
//! the registration handle.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use serde_json::json;
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterTaskProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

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
		Handle,

		ProviderType:ProviderType::Enum::Task,

		Selector:json!([{ "language": "*" }]),

		SideCarIdentifier:"cocoon-main".to_string(),

		ExtensionIdentifier:json!(Request.extension_id),

		Options:Some(json!({ "type": Request.r#type })),
	};

	Service
		.environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	Ok(Response::new(Empty {}))
}
