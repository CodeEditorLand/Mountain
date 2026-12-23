//! # LibraryMountain::RPC::CocoonService::Extension::GetExtension: fetch one extension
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
//! - `Fn(Service, Request) -> Result<Response<GetExtensionResponse>, Status>`:
//!   looks up a scanned extension by `extension_id` and projects it into
//!   `ExtensionInfo` (`id`, `display_name`, `version`, `is_active: true`,
//!   `extension_path`), defaulting missing fields to the empty string.
//! - `extension_path` is read through
//!   `ExtensionDescriptionStateDTO::LocationURI` (accepts the canonical
//!   `file://` string and legacy object shapes).
//! - `MUST` report the requested `extension_id` as `ExtensionInfo.id`.
//! - Refuses an unknown id or a failed lookup by returning no `extension`
//!   (mechanism: `.ok().flatten()` on `Result<Option<Value>, Common::Enum>`).
//!
//! ## Limits
//!
//! - Does not distinguish a lookup error from an unknown id: both yield
//!   `extension: None`.
//! - Does not propagate or log the lookup error.
use tonic::{Response, Status};
use Common::{ExtensionManagement, ExtensionManagement::Trait as _};
use Vine::Generated::{
	ExtensionInfo,
	GetExtensionRequest,
	GetExtensionResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Looks up one scanned extension and returns its `ExtensionInfo`.
///
/// # Errors
///
/// Never returns `Err`: lookup failures become an absent `extension`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetExtensionRequest,
) -> Result<Response<GetExtensionResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] get_extension: {}",
		Request.extension_id
	);

	let Found = Service
		.Environment
		.GetExtension(Request.extension_id.clone())
		.await
		.ok()
		.flatten();

	Ok(Response::new(GetExtensionResponse {
		extension:Found.map(|Value| {
			ExtensionInfo {
			display_name:M!(Value |> Key("Name") |> Texted |> Or("") |> Genic),
			extension_path:
				crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationOf(
					&Value,
				)
				.and_then(|Location| {
					crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationURI(
						Location,
					)
				})
				.unwrap_or_default(),
			id:Request.extension_id,
			is_active:true,
			version:M!(Value |> Key("Version") |> Texted |> Or("") |> Genic),
		}
		}),
	}))
}
