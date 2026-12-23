//! # LibraryMountain::RPC::CocoonService::Provider::RegisterSemanticTokensProvider: semantic-tokens provider registration
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: stores a
//!   provider registration for `Request.handle` with type
//!   `ProviderType::Enum::SemanticTokens`, selector `[{"language":
//!   <language_selector>}]`, no options and sidecar `"cocoon-main"`, then
//!   replies `Empty`. `Request` is `RegisterSemanticTokensProviderRequest`,
//!   which also carries the legend.
//! - Refuses nothing: always returns `Ok(Empty)` (mechanism: no error path).
//!
//! ## Limits
//!
//! - Does not store the request's legend; only handle, selector and extension
//!   id reach the provider registry.
//! - Does not validate `Request.handle`, `Request.language_selector` or
//!   `Request.extension_id`.
//! - Does not deduplicate providers.
use tonic::{Response, Status};
use Common::LanguageFeature::DTO::ProviderType;
use Vine::Generated::{Empty, RegisterSemanticTokensProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Registers a semantic-tokens provider in the extension provider registry and
/// replies `Empty`.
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
