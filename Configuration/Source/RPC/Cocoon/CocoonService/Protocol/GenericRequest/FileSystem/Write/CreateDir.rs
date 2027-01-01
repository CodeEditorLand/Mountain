//! # GenericRequest::FileSystem::Write::CreateDir: make a directory tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   creates the directory named by `path` (object), a bare string, or the
//!   first positional URI through `Environment::CreateDirectory`, honouring the
//!   `recursive` option (default `true`).
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::CreateDirectory::Fn` with the same `Recursive`;
//!   an unregistered scheme returns `-32000` and `"fs.createDir: No file system
//!   provider registered for scheme '<scheme>'"` (mechanism:
//!   `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - Refuses a failed creation: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"fs.createDir: <Error>"` (mechanism: `match`).
//! - Refuses a partial tree when recursive: `create_dir_all` builds the whole
//!   chain or fails (mechanism: `Result` from `create_dir_all`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).
//! - Does not report which parent failed.

/// Create a directory tree at the request's path.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

	let Recursive =
		super::super::ProviderForward::Flag::Fn(&Params, "recursive", true);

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

		return match Bridge::CreateDirectory::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),

			Recursive,
		)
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

	match Environment.CreateDirectory(&Path, Recursive).await {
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

use serde_json::Value;

use tonic::Response;

use Common::FileSystem::Writer::ContractWriter as _;

use Vine::Generated::GenericResponse;

use crate::Environment::{
	FileSystemProvider::{Bridge, Registry},
	MountainEnvironment::MountainEnvironment,
};
