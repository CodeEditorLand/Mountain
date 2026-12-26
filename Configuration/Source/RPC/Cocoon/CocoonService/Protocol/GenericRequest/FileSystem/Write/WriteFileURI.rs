//! # GenericRequest::FileSystem::Write::WriteFileURI: write a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: writes the
//!   `content` bytes to `uri` (object), a bare string, or the first positional
//!   URI after decoding a `file://` URI or `URIComponents` object to a native
//!   path, and replies `null`.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::WriteFile::Fn`; an unregistered scheme returns `-32000`
//!   and `"writeFile: No file system provider registered for scheme
//!   '<scheme>'"` (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - `MUST` decode `file://` before touching the filesystem (mechanism:
//!   `file::ToPath::Fn`), so percent escapes and the Windows `/C:/...` drive
//!   form become a real path.
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::URI::Fn`).
//! - `content` may be the object `content` field, the second positional
//!   argument, a byte array, a VSBuffer wrapper, a numeric-keyed object or a
//!   base64 string; anything else becomes an empty byte vector.
//! - Does not create missing parent directories for local `file:` paths;
//!   provider-scheme writes ensure the parent directory through the bridge.

/// Write the request's `content` bytes to its URI.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, true);

	let Content:Vec<u8> =
		super::super::super::Parameters::Bytes::Fn(&Params, "content", 1);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID,

					"writeFile",

					Message,
				);
			},
		};

		let Create =
			super::super::ProviderForward::Flag::Fn(&Params, "create", true);

		let Overwrite =
			super::super::ProviderForward::Flag::Fn(&Params, "overwrite", true);

		return match Bridge::WriteFile::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),

			Content,

			serde_json::json!({ "create": Create, "overwrite": Overwrite }),
		)
		.await
		{
			Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID,

					"writeFile",

					Message,
				)
			},
		};
	}

	let URI = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match tokio::fs::write(&URI, &Content).await {
		Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("writeFile: {}", Error),
			)
		},
	}
}

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
