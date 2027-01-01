//! # GenericRequest::FileSystem::Write::WriteFileURI: write a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   writes the `content` bytes to `uri` (object), a bare string, or the first
//!   positional URI after decoding a `file://` URI or `URIComponents` object
//!   to a native path through `Environment::WriteFile`, honouring the `create`
//!   and `overwrite` options (both default `true`), and replies `null`.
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
//! - Local writes stage through a sibling temporary file and create missing
//!   parent directories (mechanism: `Environment::WriteFile`).

/// Write the request's `content` bytes to its URI.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, true);

	let Content:Vec<u8> =
		super::super::super::Parameters::Bytes::Fn(&Params, "content", 1);

	let Create =
		super::super::ProviderForward::Flag::Fn(&Params, "create", true);

	let Overwrite =
		super::super::ProviderForward::Flag::Fn(&Params, "overwrite", true);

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

	match Environment.WriteFile(&URI, Content, Create, Overwrite).await {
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

use Common::FileSystem::Writer::ContractWriter as _;

use Vine::Generated::GenericResponse;

use crate::Environment::{
	FileSystemProvider::{Bridge, Registry},
	MountainEnvironment::MountainEnvironment,
};
