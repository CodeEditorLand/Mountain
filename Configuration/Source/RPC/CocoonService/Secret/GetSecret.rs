//! # Mountain::RPC::CocoonService::Secret::GetSecret
//!
//! ## What this is
//!
//! Reads a value from the OS keychain; the gRPC proto carries only `key` and
//! the app name serves as the keyring service scope.
//!
//! ## What it refuses
//!
//! - A missing key returns an empty string; provider failures are logged as
//!   warnings and returned as `Status::internal` with `"get_secret: …"`.
use tonic::{Response, Status};

use CommonLibrary::{Secret, Secret::Provider::Trait as _};

use ::Vine::Generated::{GetSecretRequest, GetSecretResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetSecretRequest,
) -> Result<Response<GetSecretResponse>, Status> {

	dev_log!("cocoon", "[CocoonService] get_secret: key={}", Request.key);

	match Service
		.environment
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
