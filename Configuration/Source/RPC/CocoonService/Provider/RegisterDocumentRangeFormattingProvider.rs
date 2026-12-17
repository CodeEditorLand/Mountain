//! # Mountain::RPC::CocoonService::Provider::RegisterDocumentRangeFormattingProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-side document-range-formatting provider
//! (`ProviderType::Enum::DocumentRangeFormatting`).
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
		"[CocoonService] Registering document-range-formatting provider for \
		 '{}' with handle {}",
		Request.language_selector,
		Request.handle
	);

	Service.RegisterProvider(
		Request.handle,
		ProviderType::Enum::DocumentRangeFormatting,
		&Request.language_selector,
		&Request.extension_id,
	);

	Ok(Response::new(Empty {}))
}
