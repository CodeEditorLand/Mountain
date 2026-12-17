//! # Mountain::RPC::CocoonService::Provider::RegisterCallHierarchyProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-side call-hierarchy provider
//! (`ProviderType::Enum::CallHierarchy`).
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
		"[CocoonService] Registering call-hierarchy provider for '{}' with \
		 handle {}",
		Request.language_selector,
		Request.handle
	);

	Service.RegisterProvider(
		Request.handle,
		ProviderType::Enum::CallHierarchy,
		&Request.language_selector,
		&Request.extension_id,
	);

	Ok(Response::new(Empty {}))
}
