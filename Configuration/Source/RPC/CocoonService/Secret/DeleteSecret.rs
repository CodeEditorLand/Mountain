//! # Mountain::RPC::CocoonService::Secret::DeleteSecret
//!
//! ## What this is
//!
//! Removes a value from the OS keychain via the environment's secret provider.
//!
//! ## What it refuses
//!
//! - Provider failures: logged as a warning and returned as `Status::internal`
//!   with `"delete_secret: …"`.
use tonic::{Response, Status};
use CommonLibrary::{Secret, Secret::Provider::Trait as _};
use ::Vine::Generated::{DeleteSecretRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:DeleteSecretRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!("cocoon", "[CocoonService] delete_secret: key={}", Request.key);

	match Service
		.environment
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
