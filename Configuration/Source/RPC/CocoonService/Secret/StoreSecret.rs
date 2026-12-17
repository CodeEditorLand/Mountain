//! # Mountain::RPC::CocoonService::Secret::StoreSecret
//!
//! ## What this is
//!
//! Persists a value to the OS keychain via the environment's secret provider.
//!
//! ## What it refuses
//!
//! - Provider failures: logged as a warning and returned as `Status::internal`
//!   with `"store_secret: …"`.
use tonic::{Response, Status};
use CommonLibrary::{Secret, Secret::Provider::Trait as _};
use ::Vine::Generated::{Empty, StoreSecretRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:StoreSecretRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!("cocoon", "[CocoonService] store_secret: key={}", Request.key);

	match Service
		.environment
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
