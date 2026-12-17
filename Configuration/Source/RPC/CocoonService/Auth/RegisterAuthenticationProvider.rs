//! # Mountain::RPC::CocoonService::Auth::RegisterAuthenticationProvider
//!
//! ## What this is
//!
//! Registers an authentication provider in `ApplicationState` (hash of the
//! provider id as handle, selector `{provider: id}`, label and
//! `supportsMultipleAccounts` options) so later `GetAuthenticationSession` calls
//! can resolve the handle.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use serde_json::json;
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterAuthenticationProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterAuthenticationProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering Authentication Provider: id={}",
		Request.id
	);

	let Handle = Request
		.id
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

	let DTO = ProviderRegistrationDTO {
		Handle,

		ProviderType:ProviderType::Enum::Authentication,

		Selector:json!([{ "provider": Request.id }]),

		SideCarIdentifier:"cocoon-main".to_string(),

		ExtensionIdentifier:json!(Request.extension_id),

		Options:Some(json!({
			"label": Request.label,
			"supportsMultipleAccounts": Request.supports_multiple_accounts,
		})),
	};

	Service
		.environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	Ok(Response::new(Empty {}))
}
