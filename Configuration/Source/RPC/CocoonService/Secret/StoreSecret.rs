//! # LibraryMountain::RPC::CocoonService::Secret::StoreSecret: stores one secret
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: calls
//!   `StoreSecret` with an empty extension namespace, `Request.key` and
//!   `Request.value`, and returns `Empty` on success.
//! - `MUST NOT` namespace the secret by extension: the namespace argument is
//!   `String::new()`.
//! - Refuses a provider failure with `Status::internal` prefixed
//!   `"store_secret: "` after logging a warning (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate the key or value before calling the provider.
//! - Does not distinguish keychain access failures from other provider errors.
use tonic::{Response, Status};

use Common::{Secret, Secret::Provider::Trait as _};

use Vine::Generated::{Empty, StoreSecretRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Stores one secret under `Request.key` and returns an empty response.
///
/// # Errors
///
/// Returns `Status::internal` when the environment secret provider fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:StoreSecretRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!("cocoon", "[CocoonService] store_secret: key={}", Request.key);

	match Service
		.Environment
		.StoreSecret(String::new(), Request.key.clone(), Request.value)
		.await
	{
		Ok(()) => Ok(Response::new(Empty {})),

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] store_secret failed key={}: {}",

				Request.key,

				Error
			);

			Err(Status::internal(format!("store_secret: {}", Error)))
		},
	}
}
