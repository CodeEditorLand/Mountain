//! # Mountain::RPC::CocoonService::Provider::RegisterOnTypeFormattingProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-side on-type-formatting provider using the
//! type-formatting-specific request shape (carries trigger characters) and
//! `ProviderType::Enum::OnTypeFormatting`.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterOnTypeFormattingProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterOnTypeFormattingProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering On Type Formatting Provider"
	);

	Service.RegisterProvider(
		Request.handle,
		ProviderType::Enum::OnTypeFormatting,
		&Request.language_selector,
		&Request.extension_id,
	);

	Ok(Response::new(Empty {}))
}
