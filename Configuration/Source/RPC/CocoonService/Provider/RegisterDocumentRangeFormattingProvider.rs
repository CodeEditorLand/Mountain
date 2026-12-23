//! # LibraryMountain::RPC::CocoonService::Provider::RegisterDocumentRangeFormattingProvider: range-formatting provider registration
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
//!   `ProviderType::Enum::DocumentRangeFormatting`, selector `[{"language":
//!   <language_selector>}]`, no options and sidecar `"cocoon-main"`, then
//!   replies `Empty`.
//! - Refuses nothing: always returns `Ok(Empty)` (mechanism: no error path).
//!
//! ## Limits
//!
//! - Does not validate `Request.handle`, `Request.language_selector` or
//!   `Request.extension_id`.
//! - Does not deduplicate providers.
use tonic::{Response, Status};
use Common::LanguageFeature::DTO::ProviderType;
use Vine::Generated::{Empty, RegisterProviderRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Registers a document-range-formatting provider in the extension provider
/// registry and replies `Empty`.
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
