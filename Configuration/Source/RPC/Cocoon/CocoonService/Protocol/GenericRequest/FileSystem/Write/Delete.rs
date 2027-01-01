//! # GenericRequest::FileSystem::Write::Delete: remove a file or a tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   removes `path` (object), a bare string, or the first positional URI
//!   through `Environment::Delete`, honouring the `recursive` (default `true`)
//!   and `useTrash` (default `false`) options.
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::Delete::Fn` with `{recursive, useTrash}` (both
//!   default to `true`/`false`, matching the local recursive delete); an
//!   unregistered scheme returns `-32000` and `"fs.delete: No file system
//!   provider registered for scheme '<scheme>'"` (mechanism:
//!   `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - Refuses a failed removal: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.delete: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).
//! - Does not distinguish a missing path from another I/O error.

/// Delete a file, or a directory tree, at the request's path.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

	let Recursive =
		super::super::ProviderForward::Flag::Fn(&Params, "recursive", true);

	let UseTrash =
		super::super::ProviderForward::Flag::Fn(&Params, "useTrash", false);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID,

					"fs.delete",

					Message,
				);
			},
		};

		return match Bridge::Delete::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),

			serde_json::json!({ "recursive": Recursive, "useTrash": UseTrash }),
		)
		.await
		{
			Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID,

					"fs.delete",

					Message,
				)
			},
		};
	}

	let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match Environment.Delete(&Path, Recursive, UseTrash).await {
		Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("fs.delete: {}", Error),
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
