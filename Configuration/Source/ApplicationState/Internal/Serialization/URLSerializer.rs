//! # LibraryMountain::ApplicationState::Internal::Serialization::URLSerializer: URL to JSON string
//!
//! ## Contract
//!
//! - `Fn(<URLInstance>, <SerializerInstance>) -> Result<S::Ok, S::Error>`:
//!   serializes the URL's string form as a JSON string.
//! - `MUST` propagate the serializer error unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Logs the URL under the `ipc` tag before serializing.

use serde::Serializer;

use url::Url;

use crate::dev_log;

/// Serializes a `url::Url` as its string representation.
///
/// # Errors
///
/// Returns `S::Error` when the underlying serializer fails.
pub fn Fn<S>(
	URLInstance:&Url,

	SerializerInstance:S,
) -> Result<S::Ok, S::Error>
where
	S: Serializer, {

	let url_string = URLInstance.as_str();

	dev_log!("ipc", "[URLSerializer] Serializing URL: {}", url_string);

	SerializerInstance.serialize_str(url_string)
}
