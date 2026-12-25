//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::URI: document URI helpers
//!
//! ## Contract
//!
//! - `URIString::Fn(&Value) -> String`: converts a URI-shaped JSON value (a
//!   string, `{ external }`, `{ value }` or a serialized URIComponents object)
//!   into a URI string.
//! - `ParsedURI::Fn(&str, &str) -> Result<URL, String>`: parses text as a URI,
//!   returning the labelled error string on failure.
//!
//! ## Limits
//!
//! - Neither helper resolves or creates target documents.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// URI-shaped value to string conversion.
#[path = "URI/URIString.rs"]
pub mod URIString;

/// URI parser with labelled errors.
#[path = "URI/ParsedURI.rs"]
pub mod ParsedURI;
