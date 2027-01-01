//! # GenericRequest::FileSystem::Write::WriteFile: write a file by path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   writes the `content` bytes to `path` (object), a bare string, or the first
//!   positional URI through `Environment::WriteFile`, honouring the `create`
//!   and `overwrite` options (both default `true`), and replies `null`.
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::WriteFile::Fn` with `{create, overwrite}`
//!   options (both default `true`); an unregistered scheme returns `-32000` and
//!   `"fs.writeFile: No file system provider registered for scheme '<scheme>'"`
//!   (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).
//! - `content` may be the object `content` field, the second positional
//!   argument, a byte array, a VSBuffer wrapper, a numeric-keyed object or a
//!   base64 string; anything else becomes an empty byte vector.
//! - Local writes stage through a sibling temporary file and create missing
//!   parent directories (mechanism: `Environment::WriteFile`).

/// Write the request's `content` bytes to its path.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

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

					"fs.writeFile",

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

					"fs.writeFile",

					Message,
				)
			},
		};
	}

	let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match Environment.WriteFile(&Path, Content, Create, Overwrite).await {
		Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("fs.writeFile: {}", Error),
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
