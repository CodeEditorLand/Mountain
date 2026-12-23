//! # GenericRequest::FileSystem::WriteFileURI: write a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: writes the
//!   `content` bytes to `uri` (object), a bare string, or the first positional
//!   URI after decoding a `file://` URI or `UriComponents` object to a native
//!   path, and replies `null`.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::WriteFile`; an unregistered scheme returns `-32000` and
//!   `"writeFile: No file system provider registered for scheme '<scheme>'"`
//!   (mechanism: `Registry::SchemeOf` + `match`).
//! - `MUST` decode `file://` before touching the filesystem (mechanism:
//!   `FromFilePath::ToPath`), so percent escapes and the Windows `/C:/...`
//!   drive form become a real path.
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::Uri`).
//! - `content` may be the object `content` field, the second positional
//!   argument, a byte array, a VSBuffer wrapper, a numeric-keyed object or a
//!   base64 string; anything else becomes an empty byte vector.
//! - Does not create missing parent directories for local `file:` paths;
//!   provider-scheme writes ensure the parent directory through the bridge.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Write the request's `content` bytes to its URI.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Raw = super::ProviderForward::Text(&Params, true);

	let Content:Vec<u8> =
		super::super::Parameters::Bytes(&Params, "content", 1);

	if let Some(Scheme) = Registry::SchemeOf(&Raw) {
		let Registration = match Bridge::RegistrationFor(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::ProviderForward::ForwardError(
					RequestID,
					"writeFile",
					Message,
				);
			},
		};

		let Create = super::ProviderForward::Flag(&Params, "create", true);

		let Overwrite =
			super::ProviderForward::Flag(&Params, "overwrite", true);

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

			Err(Message) => {
				super::ProviderForward::ForwardError(
					RequestID,
					"writeFile",
					Message,
				)
			},
		};
	}

	let URI = crate::IPC::URIComponents::FromFilePath::ToPath(&Raw);

	match tokio::fs::write(&URI, &Content).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("writeFile: {}", Error))
		},
	}
}
