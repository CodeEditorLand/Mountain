//! # GenericRequest::FileSystem::Delete: remove a file or a tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: removes `path`
//!   (object), a bare string, or the first positional URI with `remove_dir_all`
//!   when it is a directory, otherwise `remove_file`.
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::Delete` with `{recursive, useTrash}` (both
//!   default to `true`/`false`, matching the local recursive delete); an
//!   unregistered scheme returns `-32000` and `"fs.delete: No file system
//!   provider registered for scheme '<scheme>'"` (mechanism:
//!   `Registry::SchemeOf` + `match`).
//! - Refuses a failed removal: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.delete: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Checks `is_dir` before deleting; a path that changes type in between is
//!   handled by the chosen call and may fail.
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path`).
//! - Does not distinguish a missing path from another I/O error.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Delete a file, or a directory tree, at the request's path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Raw = super::ProviderForward::Text(&Params, false);

	if let Some(Scheme) = Registry::SchemeOf(&Raw) {
		let Registration = match Bridge::RegistrationFor(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::ProviderForward::ForwardError(
					RequestID,
					"fs.delete",
					Message,
				);
			},
		};

		let Recursive = Params
			.get("recursive")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let UseTrash = Params
			.get("useTrash")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Resource = super::ProviderForward::Resource(&Params, &Raw);

		return match Bridge::Delete(
			&Registration,
			Resource,
			serde_json::json!({ "recursive": Recursive, "useTrash": UseTrash }),
		)
		.await
		{
			Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

			Err(Message) => super::ProviderForward::ForwardError(
				RequestID,
				"fs.delete",
				Message,
			),
		};
	}

	let Path = crate::IPC::URIComponents::FromFilePath::ToPath(&Raw);

	match match Path.is_dir() {
		true => tokio::fs::remove_dir_all(&Path).await,

		false => tokio::fs::remove_file(&Path).await,
	} {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.delete: {}", Error))
		},
	}
}
