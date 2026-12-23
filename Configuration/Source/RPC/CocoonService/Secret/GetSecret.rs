//! # LibraryMountain::RPC::CocoonService::Secret::GetSecret: secret retrieval handler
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
//! - `Fn(<Service>, <Request>) -> Result<Response<GetSecretResponse>, Status>`:
//!   calls `Environment.GetSecret("", Request.key)` (empty extension id) and
//!   replies with the stored value, or an empty string when the key is absent.
//! - Refuses provider failures with `Status::internal` `"get_secret: ..."`
//!   after logging a warning (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not scope the key to an extension; the extension id passed is always
//!   empty.
//! - Does not distinguish a missing key from a stored empty value; both return
//!   an empty string.
use tonic::{Response, Status};
use Common::{Secret, Secret::Provider::Trait as _};
use Vine::Generated::{GetSecretRequest, GetSecretResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Reads the requested key from the environment's secret provider and replies
/// with its value.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetSecretRequest,
) -> Result<Response<GetSecretResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] get_secret: key={}", Request.key);

	match Service
		.Environment
		.GetSecret(String::new(), Request.key.clone())
		.await
	{
		Ok(Some(Value)) => Ok(Response::new(GetSecretResponse { value:Value })),

		Ok(None) => {
			Ok(Response::new(GetSecretResponse { value:String::new() }))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] get_secret failed key={}: {}",
				Request.key,
				Error
			);

			Err(Status::internal(format!("get_secret: {}", Error)))
		},
	}
}
