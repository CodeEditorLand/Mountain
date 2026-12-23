//! # LibraryMountain::RPC::CocoonService::Secret::DeleteSecret: secret deletion handler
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: calls
//!   `Environment.DeleteSecret("", Request.key)` (empty extension id) and
//!   replies `Empty`.
//! - Refuses provider failures with `Status::internal` `"delete_secret: ..."`
//!   after logging a warning (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not scope the key to an extension; the extension id passed is always
//!   empty.
//! - Does not distinguish a missing key from a successful delete; the provider
//!   treats `NoEntry` as success.
use tonic::{Response, Status};
use Common::{Secret, Secret::Provider::Trait as _};
use Vine::Generated::{DeleteSecretRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Deletes the requested key from the environment's secret provider and
/// replies `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:DeleteSecretRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!("cocoon", "[CocoonService] delete_secret: key={}", Request.key);

	match Service
		.Environment
		.DeleteSecret(String::new(), Request.key.clone())
		.await
	{
		Ok(()) => Ok(Response::new(Empty {})),

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] delete_secret failed key={}: {}",
				Request.key,
				Error
			);

			Err(Status::internal(format!("delete_secret: {}", Error)))
		},
	}
}
