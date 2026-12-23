//! # LibraryMountain::RPC::CocoonService::Auth::RegisterAuthenticationProvider: provider registration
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: computes a
//!   handle from `Request.id`, registers an `Authentication` provider with
//!   selector `[{"provider": id}]` and options `{label,
//!   supportsMultipleAccounts}`, and replies `Empty`.
//! - `MUST` store `SideCarIdentifier` as `"cocoon-main"` so session lookups
//!   route to the Cocoon sidecar.
//! - Refuses nothing: always returns `Ok(Empty)` (mechanism: no error path).
//!
//! ## Limits
//!
//! - Does not validate `Request.id`; an empty id hashes to handle 0 and is
//!   still registered.
//! - Does not deduplicate providers.
use serde_json::json;
use tonic::{Response, Status};
use Common::LanguageFeature::DTO::ProviderType;
use Vine::Generated::{Empty, RegisterAuthenticationProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Registers an authentication provider in `ApplicationState` and replies
/// `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterAuthenticationProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering Authentication Provider: id={}",
		Request.id
	);

	let Handle = Request
		.id
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

	let DTO = ProviderRegistrationDTO {
		ExtensionIdentifier:json!(Request.extension_id),

		Handle,

		Options:Some(json!({
			"label": Request.label,
			"supportsMultipleAccounts": Request.supports_multiple_accounts,
		})),

		ProviderType:ProviderType::Enum::Authentication,

		Selector:json!([{ "provider": Request.id }]),

		SideCarIdentifier:"cocoon-main".to_string(),
	};

	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	Ok(Response::new(Empty {}))
}
