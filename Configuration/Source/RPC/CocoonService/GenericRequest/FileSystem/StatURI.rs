//! # GenericRequest::FileSystem::StatURI: describe a path by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: returns
//!   `{is_directory, is_file, mtime, size, type}` for `uri` (object), a bare
//!   string, or the first positional URI after decoding a `file://` URI or
//!   `UriComponents` object to a native path, where `type` is `2` for a
//!   directory and `1` otherwise.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::Stat` and mapped with `ProviderForward::StatJson`; an
//!   unregistered scheme returns `-32000` and `"stat: No file system provider
//!   registered for scheme '<scheme>'"` (mechanism: `Registry::SchemeOf` +
//!   `match`).
//! - `MUST` decode `file://` before touching the filesystem (mechanism:
//!   `FromFilePath::FromRequest`), so percent escapes and the Windows `/C:/...`
//!   drive form become a real path.
//! - Refuses a metadata failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"stat: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::Uri`).
//! - `mtime` is `0` when the time is unreadable or precedes the epoch.
//! - Follows symlinks (`metadata`, not `symlink_metadata`).

use std::time::UNIX_EPOCH;

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Describe the path named by the request's URI.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Raw = super::ProviderForward::Text(&Params, true);

	if let Some(Scheme) = Registry::SchemeOf(&Raw) {
		let Registration = match Bridge::RegistrationFor(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::ProviderForward::ForwardError(
					RequestID, "stat", Message,
				);
			},
		};

		let Resource = super::ProviderForward::Resource(&Params, &Raw);

		return match Bridge::Stat(&Registration, Resource).await {
			Ok(Reply) => {
				match super::ProviderForward::StatJson(&Reply) {
					Ok(Json) => super::Ok::Fn(RequestID, &Json),

					Err(Message) => {
						super::ProviderForward::ForwardError(
							RequestID, "stat", Message,
						)
					},
				}
			},

			Err(Message) => {
				super::ProviderForward::ForwardError(RequestID, "stat", Message)
			},
		};
	}

	let URI = crate::IPC::URIComponents::FromFilePath::ToPath(&Raw);

	match tokio::fs::metadata(&URI).await {
		Ok(Meta) => {
			let Mtime = M!(Meta.modified().ok()
				.and_then(|T| T.duration_since(UNIX_EPOCH).ok())
				.map(|D| D.as_millis() as u64)
				|> Default);

			super::Ok::Fn(
				RequestID,
				&json!({
					"is_directory": Meta.is_dir(),
					"is_file": Meta.is_file(),
					"mtime": Mtime,
					"size": Meta.len(),
					"type": match Meta.is_dir() { true => 2, false => 1 },
				}),
			)
		},

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("stat: {}", Error))
		},
	}
}
