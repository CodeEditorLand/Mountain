//! # GenericRequest::FileSystem::Read::Stat: describe a path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: returns
//!   `{is_directory, is_file, mtime, size, type}` for `path` (object), a bare
//!   string, or the first positional URI, where `type` is `2` for a directory
//!   and `1` otherwise.
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::Stat::Fn` and mapped with
//!   `ProviderForward::StatJSON::Fn`; an unregistered scheme returns `-32000`
//!   and `"fs.stat: No file system provider registered for scheme '<scheme>'"`
//!   (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - `MUST` report `mtime` in milliseconds since the Unix epoch, or `0` when
//!   the time cannot be read (mechanism: `Default`).
//! - Refuses a metadata failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"fs.stat: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).
//! - `mtime` is `0` both for a pre-epoch timestamp and an unreadable one.
//! - Follows symlinks (`metadata`, not `symlink_metadata`).

/// Describe the path named by the request.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID, "fs.stat", Message,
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
							RequestID, "fs.stat", Message,
						)
					},
				}
			},

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID, "fs.stat", Message,
				)
			},
		};
	}

	let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match tokio::fs::metadata(&Path).await {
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
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("fs.stat: {}", Error),
			)
		},
	}
}

use std::time::UNIX_EPOCH;

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
