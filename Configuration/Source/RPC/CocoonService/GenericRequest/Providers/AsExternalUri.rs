//! # Providers::AsExternalUri: resolve a MainThread external URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   reads the URI from the object `uri` field or the first positional value
//!   (MainThread `$asExternalUri(uri, options)`), parses it as a URL, and
//!   returns a `UriComponents`-shaped object `{scheme, authority, path, query,
//!   fragment}`.
//! - `MUST` fall back to `file:///` when the URI does not parse, matching the
//!   `env:asExternalUri` IPC handler (mechanism: `or_else`).
//! - Refuses a fallback URL parse failure with `-32000` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not resolve tunnels or remote authorities; it echoes the parsed
//!   components.
//! - A bare filesystem path is treated as an invalid URL and becomes `file:///`
//!   (the IPC handler has the same limit).

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Parse the request URI and return its components.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	_Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URIStr = super::super::Parameters::Uri(&Params);

	match URIStr.parse::<url::Url>().or_else(|_| url::Url::parse("file:///")) {
		Ok(Parsed) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({
					"authority": Parsed.authority(),
					"fragment": Parsed.fragment().unwrap_or(""),
					"path": Parsed.path(),
					"query": Parsed.query().unwrap_or(""),
					"scheme": Parsed.scheme(),
				}),
			)
		},

		Err(Why) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("asExternalUri: {}", Why),
			)
		},
	}
}
