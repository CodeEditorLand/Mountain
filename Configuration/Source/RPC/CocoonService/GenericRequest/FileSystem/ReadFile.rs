//! # GenericRequest::FileSystem::ReadFile: read a file by path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: reads `path`
//!   (object), a bare string, or the first positional URI and returns its bytes
//!   as a JSON number array.
//! - A path whose text carries a non-`file` URI scheme is forwarded to the
//!   extension-host provider through `Bridge::ReadFile`; an unregistered scheme
//!   returns `FileSystem::Err::Fn` with code `-32000` and `"fs.readFile: No
//!   file system provider registered for scheme '<scheme>'"` (mechanism:
//!   `Registry::SchemeOf` + `match`).
//! - Refuses a read failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.readFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path`).
//! - Applies no encoding; local bytes go through `Ok::Fn` as serialised
//!   numbers, while provider bytes are decoded from the reverse bridge's buffer
//!   reply.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Read a file by path and return its bytes.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Raw = super::ProviderForward::Text(&Params, false);

	if let Some(Scheme) = Registry::SchemeOf(&Raw) {
		let Registration = match Bridge::RegistrationFor(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::ProviderForward::ForwardError(
					RequestID,
					"fs.readFile",
					Message,
				);
			},
		};

		let Resource = super::ProviderForward::Resource(&Params, &Raw);

		return match Bridge::ReadFile(&Registration, Resource).await {
			Ok(Content) => super::Ok::Fn(RequestID, &Content),

			Err(Message) => {
				super::ProviderForward::ForwardError(
					RequestID,
					"fs.readFile",
					Message,
				)
			},
		};
	}

	let Path = crate::VSCode::base::common::uri::URI::file::ToPath(&Raw);

	match tokio::fs::read(&Path).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.readFile: {}", Error))
		},
	}
}
