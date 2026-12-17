//! # Mountain::RPC::CocoonService::Provider::RegisterCodeActionsProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-side code-actions provider
//! (`ProviderType::Enum::CodeAction`).
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering code-actions provider for '{}' with \
		 handle {}",
		Request.language_selector,
		Request.handle
	);

	Service.RegisterProvider(
		Request.handle,
		ProviderType::Enum::CodeAction,
		&Request.language_selector,
		&Request.extension_id,
	);

	Ok(Response::new(Empty {}))
}
