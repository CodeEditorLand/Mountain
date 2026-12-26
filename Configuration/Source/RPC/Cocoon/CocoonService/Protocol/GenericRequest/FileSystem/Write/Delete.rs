//! # GenericRequest::FileSystem::Write::Delete: remove a file or a tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: removes `path`
//!   (object), a bare string, or the first positional URI with `remove_dir_all`
//!   when it is a directory, otherwise `remove_file`.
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
//! - Checks `is_dir` before deleting; a path that changes type in between is
//!   handled by the chosen call and may fail.
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).
//! - Does not distinguish a missing path from another I/O error.

/// Delete a file, or a directory tree, at the request's path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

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

		let Recursive =
			super::super::ProviderForward::Flag::Fn(&Params, "recursive", true);

		let UseTrash =
			super::super::ProviderForward::Flag::Fn(&Params, "useTrash", false);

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

	match match Path.is_dir() {
		true => tokio::fs::remove_dir_all(&Path).await,

		false => tokio::fs::remove_file(&Path).await,
	} {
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

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
