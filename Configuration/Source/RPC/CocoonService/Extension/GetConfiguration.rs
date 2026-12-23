//! # LibraryMountain::RPC::CocoonService::Extension::GetConfiguration: read configuration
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
//! - `Fn(Service, Request) -> Result<Response<GetConfigurationResponse>,
//!   Status>`: composes `section.key` when both `section` and `key` are
//!   present, falls back to the non-empty side when only one is present, reads
//!   the value via `GetConfigurationValue(Key, Overrides::Struct::default())`,
//!   and returns its JSON encoding in `value`.
//! - `MUST` pass `None` as the key when both `section` and `key` are empty.
//! - Refuses a provider failure by logging a warning and returning
//!   `GetConfigurationResponse::default()` (mechanism: `match` on the awaited
//!   provider call).
//!
//! ## Limits
//!
//! - Does not propagate provider failures as gRPC errors: the call still
//!   returns `Ok` with empty `value`.
//! - Does not report JSON serialization failures: `unwrap_or_default()` turns
//!   them into empty `value` bytes.
//! - Does not use an extension identifier: only `section` and `key` select the
//!   value.

use Common::Configuration::{
	DTO::{Overrides, Overrides::Struct},
	Provider::Trait as _,
};
use tonic::{Response, Status};
use Vine::Generated::{GetConfigurationRequest, GetConfigurationResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Reads a configuration value by `section` and `key` and returns its JSON
/// bytes.
///
/// # Errors
///
/// Never returns `Err`: provider and serialization failures return an empty
/// response.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetConfigurationRequest,
) -> Result<Response<GetConfigurationResponse>, Status> {
	let Key = if Request.section.is_empty() {
		if Request.key.is_empty() { None } else { Some(Request.key.clone()) }
	} else if Request.key.is_empty() {
		Some(Request.section.clone())
	} else {
		Some(format!("{}.{}", Request.section, Request.key))
	};

	dev_log!("cocoon", "[CocoonService] get_configuration: key={:?}", Key);

	match Service
		.Environment
		.GetConfigurationValue(Key, Overrides::Struct::default())
		.await
	{
		Ok(Value) => {
			Ok(Response::new(GetConfigurationResponse {
				value:M!(serde_json::to_vec(&Value) |> Default),
			}))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] get_configuration failed: {}",
				Error
			);

			Ok(Response::new(GetConfigurationResponse::default()))
		},
	}
}
