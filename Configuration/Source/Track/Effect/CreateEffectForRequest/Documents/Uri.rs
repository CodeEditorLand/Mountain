//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::Uri: document URI helpers
//!
//! ## Contract
//!
//! - `UriString::Fn(&Value) -> String`: converts a URI-shaped JSON value (a
//!   string, `{ external }`, `{ value }` or a serialized UriComponents object)
//!   into a URI string.
//! - `ParsedURI::Fn(&str, &str) -> Result<Url, String>`: parses text as a URI,
//!   returning the labelled error string on failure.
//!
//! ## Limits
//!
//! - Neither helper resolves or creates target documents.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// URI-shaped value to string conversion.
#[path = "Uri/UriString.rs"]
pub mod UriString;

/// URI parser with labelled errors.
#[path = "Uri/ParsedURI.rs"]
pub mod ParsedURI;
