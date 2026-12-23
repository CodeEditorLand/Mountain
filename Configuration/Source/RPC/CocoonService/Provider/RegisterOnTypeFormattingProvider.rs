//! # LibraryMountain::RPC::CocoonService::Provider::RegisterOnTypeFormattingProvider: on-type-formatting provider registration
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
//!   `ProviderType::Enum::OnTypeFormatting`, selector `[{"language":
//!   <language_selector>}]`, no options and sidecar `"cocoon-main"`, then
//!   replies `Empty`. `Request` is `RegisterOnTypeFormattingProviderRequest`,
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
use Vine::Generated::{Empty, RegisterOnTypeFormattingProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Registers an on-type-formatting provider in the extension provider registry
/// and replies `Empty`.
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
