//! # GenericRequest::FileSystem::Write::CreateDir: make a directory tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: creates the
//!   directory named by `path` (object), a bare string, or the first positional
//!   URI with any missing parents (mechanism: `tokio::fs::create_dir_all`).
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::CreateDirectory::Fn` with `Recursive == true`; an
//!   unregistered scheme returns `-32000` and `"fs.createDir: No file system
//!   provider registered for scheme '<scheme>'"` (mechanism:
//!   `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - Refuses a failed creation: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"fs.createDir: <Error>"` (mechanism: `match`).
//! - Refuses a partial tree: `create_dir_all` builds the whole chain or fails
//!   (mechanism: `Result` from `create_dir_all`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).
//! - Does not report which parent failed.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Create a directory tree at the request's path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID,
					"fs.createDir",
					Message,
				);
			},
		};

		let Resource = super::super::ProviderForward::Resource::Fn(&Params, &Raw);

		return match Bridge::CreateDirectory::Fn(&Registration, Resource, true)
			.await
		{
			Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID,
					"fs.createDir",
					Message,
				)
			},
		};
	}

	let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match tokio::fs::create_dir_all(&Path).await {
		Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,
				-32000,
				format!("fs.createDir: {}", Error),
			)
		},
	}
}
