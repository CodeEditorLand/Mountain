//! # Mountain::RPC::CocoonService::Provider::RegisterSignatureHelpProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-side signature-help provider using the
//! signature-help-specific request shape (carries trigger characters) and
//! `ProviderType::Enum::SignatureHelp`.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterSignatureHelpProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterSignatureHelpProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!("cocoon", "[CocoonService] Registering Signature Help Provider");

	Service.RegisterProvider(
		Request.handle,
		ProviderType::Enum::SignatureHelp,
		&Request.language_selector,
		&Request.extension_id,
	);

	Ok(Response::new(Empty {}))
}
