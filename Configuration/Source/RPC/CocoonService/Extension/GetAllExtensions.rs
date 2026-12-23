//! # LibraryMountain::RPC::CocoonService::Extension::GetAllExtensions: list extensions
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
//! - `Fn(Service, Request) -> Result<Response<GetAllExtensionsResponse>,
//!   Status>`: returns every scanned extension projected into the gRPC
//!   `ExtensionInfo` shape (`id`, `display_name`, `version`, `is_active: true`,
//!   `extension_path`).
//! - `MUST` read `identifier`, `name`, `version` and `extensionLocation`
//!   (camelCase serialized DTO keys, with the PascalCase spellings as fallback)
//!   from each scanned extension value and default missing fields to the empty
//!   string.
//! - `ExtensionLocation` is read through
//!   `ExtensionDescriptionStateDTO::LocationOf` / `LocationURI`, so both the
//!   camelCase serialized DTO key and the PascalCase object key resolve and
//!   legacy object shapes are converted to a canonical `file://` URL.
//!
//! ## Limits
//!
//! - Does not report a `GetExtensions` failure: `unwrap_or_default()` turns it
//!   into an empty list.
//! - Does not drop null or malformed entries: each becomes an `ExtensionInfo`
//!   with empty strings and `is_active: true`.
use tonic::{Response, Status};
use Common::{ExtensionManagement, ExtensionManagement::Trait as _};
use Vine::Generated::{Empty, ExtensionInfo, GetAllExtensionsResponse};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Returns every scanned extension as `ExtensionInfo` entries.
///
/// # Errors
///
/// Never returns `Err`: provider failures are replaced by an empty list.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	_Request:Empty,
) -> Result<Response<GetAllExtensionsResponse>, Status> {
	let Extensions = M!(Service.Environment.GetExtensions().await |> Default);

	Ok(Response::new(GetAllExtensionsResponse {
		extensions:Extensions
			.iter()
			.map(|Value| {
				let Field = |Camel:&str, Pascal:&str| -> String {
					Value
						.get(Camel)
						.or_else(|| Value.get(Pascal))
						.and_then(serde_json::Value::as_str)
						.unwrap_or("")
						.to_string()
				};

				let Identifier = Value
					.get("identifier")
					.or_else(|| Value.get("Identifier"))
					.and_then(|Identifier| {
						Identifier
							.get("value")
							.and_then(serde_json::Value::as_str)
							.or_else(|| Identifier.as_str())
					})
					.unwrap_or("")
					.to_string();

				ExtensionInfo {
				display_name:Field("name", "Name"),
				extension_path:
					crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationOf(
						Value,
					)
					.and_then(|Location| {
						crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationURI(
							Location,
						)
					})
					.unwrap_or_default(),
				id:Identifier,
				is_active:true,
				version:Field("version", "Version"),
			}
			})
			.collect(),
	}))
}
