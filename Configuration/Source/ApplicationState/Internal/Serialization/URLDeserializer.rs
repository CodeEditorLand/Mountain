//! # LibraryMountain::ApplicationState::Internal::Serialization::URLDeserializer: JSON string to URL
//!
//! ## Contract
//!
//! - `Fn(<DeserializerInstance>) -> Result<Url, D::Error>`: deserializes a JSON
//!   string and parses it as a `url::Url`.
//! - Refuses an unparseable URL string with `serde::de::Error::custom`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Logs every string under the `ipc` tag, including invalid URLs.

use serde::{Deserializer, de::Deserialize};

use url::Url;

use crate::dev_log;

/// Deserializes a JSON string into a `url::Url`.
///
/// # Errors
///
/// Returns `D::Error` when the input is not a string or the string is not a
/// valid URL.
pub fn Fn<'de, D>(DeserializerInstance:D) -> Result<Url, D::Error>
where
	D: Deserializer<'de>, {

	let string_value = String::deserialize(DeserializerInstance)?;

	dev_log!("ipc", "[URLDeserializer] Deserializing URL: {}", string_value);

	Url::parse(&string_value).map_err(serde::de::Error::custom)
}
