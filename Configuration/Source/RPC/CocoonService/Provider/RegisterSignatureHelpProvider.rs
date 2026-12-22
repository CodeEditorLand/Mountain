//! # LibraryMountain::RPC::CocoonService::Provider::RegisterSignatureHelpProvider: signature-help provider registration
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: stores a
//!   provider registration for `Request.handle` with type
//!   `ProviderType::Enum::SignatureHelp`, selector `[{"language":
//!   <language_selector>}]`, no options and sidecar `"cocoon-main"`, then
//!   replies `Empty`. `Request` is `RegisterSignatureHelpProviderRequest`,
//!   which also carries trigger characters.
//! - Refuses nothing: always returns `Ok(Empty)` (mechanism: no error path).
//!
//! ## Limits
//!
//! - Does not store the request's trigger characters; only handle, selector and
//!   extension id reach the provider registry.
//! - Does not validate `Request.handle`, `Request.language_selector` or
//!   `Request.extension_id`.
//! - Does not deduplicate providers.
use tonic::{Response, Status};

use Common::LanguageFeature::DTO::ProviderType;

use Vine::Generated::{Empty, RegisterSignatureHelpProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Registers a signature-help provider in the extension provider registry and
/// replies `Empty`.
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
