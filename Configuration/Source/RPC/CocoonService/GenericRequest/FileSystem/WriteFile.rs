//! # GenericRequest::FileSystem::WriteFile: write a file by path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: writes the
//!   `content` bytes to `path` (object), a bare string, or the first positional
//!   URI, creating or truncating the file, and replies `null`.
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::WriteFile` with `{create, overwrite}` options
//!   (both default `true`); an unregistered scheme returns `-32000` and
//!   `"fs.writeFile: No file system provider registered for scheme
//!   '<scheme>'"` (mechanism: `Registry::SchemeOf` + `match`).
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path`).
//! - `content` may be the object `content` field, the second positional
//!   argument, a byte array, a VSBuffer wrapper, a numeric-keyed object or a
//!   base64 string; anything else becomes an empty byte vector.
//! - Does not create missing parent directories.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Write the request's `content` bytes to its path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Raw = super::ProviderForward::Text(&Params, false);

	let Content:Vec<u8> =
		super::super::Parameters::Bytes(&Params, "content", 1);

	if let Some(Scheme) = Registry::SchemeOf(&Raw) {
		let Registration = match Bridge::RegistrationFor(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::ProviderForward::ForwardError(
					RequestID,
					"fs.writeFile",
					Message,
				);
			},
		};

		let Create = Params
			.get("create")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let Overwrite = Params
			.get("overwrite")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let Resource = super::ProviderForward::Resource(&Params, &Raw);

		return match Bridge::WriteFile(
			&Registration,
			Resource,
			Content,
			serde_json::json!({ "create": Create, "overwrite": Overwrite }),
		)
		.await
		{
			Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

			Err(Message) => super::ProviderForward::ForwardError(
				RequestID,
				"fs.writeFile",
				Message,
			),
		};
	}

	let Path = crate::IPC::URIComponents::FromFilePath::ToPath(&Raw);

	match tokio::fs::write(&Path, &Content).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(
				RequestID,
				-32000,
				format!("fs.writeFile: {}", Error),
			)
		},
	}
}
