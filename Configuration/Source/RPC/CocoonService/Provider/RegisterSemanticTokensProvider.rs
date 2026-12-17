//! # Mountain::RPC::CocoonService::Provider::RegisterSemanticTokensProvider
//!
//! ## What this is
//!
//! Registers a Cocoon-side semantic-tokens provider using the
//! semantic-tokens-specific request shape (which carries the legend) and
//! `ProviderType::Enum::SemanticTokens`.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies `Empty`.
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use ::Vine::Generated::{Empty, RegisterSemanticTokensProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterSemanticTokensProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!("cocoon", "[CocoonService] Registering Semantic Tokens Provider");

	Service.RegisterProvider(
		Request.handle,
		ProviderType::Enum::SemanticTokens,
		&Request.language_selector,
		&Request.extension_id,
	);

	Ok(Response::new(Empty {}))
}
