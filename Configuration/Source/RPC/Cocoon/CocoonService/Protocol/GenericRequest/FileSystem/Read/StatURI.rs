//! # GenericRequest::FileSystem::Read::StatURI: describe a path by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: returns
//!   `{is_directory, is_file, mtime, size, type}` for `uri` (object), a bare
//!   string, or the first positional URI after decoding a `file://` URI or
//!   `URIComponents` object to a native path, where `type` is `2` for a
//!   directory and `1` otherwise.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::Stat::Fn` and mapped with
//!   `ProviderForward::StatJSON::Fn`; an unregistered scheme returns `-32000`
//!   and `"stat: No file system provider registered for scheme '<scheme>'"`
//!   (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - `MUST` decode `file://` before touching the filesystem (mechanism:
//!   `file::FromRequest::Fn`), so percent escapes and the Windows `/C:/...`
//!   drive form become a real path.
//! - Refuses a metadata failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"stat: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::URI::Fn`).
//! - `mtime` is `0` when the time is unreadable or precedes the epoch.
//! - Follows symlinks (`metadata`, not `symlink_metadata`).

/// Describe the path named by the request's URI.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, true);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID, "stat", Message,
				);
			},
		};

		return match Bridge::Stat::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),
		)
		.await
		{
			Ok(Reply) => {
				match super::super::ProviderForward::StatJSON::Fn(&Reply) {
					Ok(JSON) => super::super::Ok::Fn(RequestID, &JSON),

					Err(Message) => {
						super::super::ProviderForward::ForwardError::Fn(
							RequestID, "stat", Message,
						)
					},
				}
			},

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID, "stat", Message,
				)
			},
		};
	}

	let URI = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match tokio::fs::metadata(&URI).await {
		Ok(Meta) => {
			let Mtime = M!(Meta.modified().ok()
				.and_then(|T| T.duration_since(UNIX_EPOCH).ok())
				.map(|D| D.as_millis() as u64)
				|> Default);

			super::super::Ok::Fn(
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
			super::super::Err::Fn(RequestID, -32000, format!("stat: {}", Error))
		},
	}
}

use std::time::UNIX_EPOCH;

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
