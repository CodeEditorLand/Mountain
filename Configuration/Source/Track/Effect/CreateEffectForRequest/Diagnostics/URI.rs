//! # CreateEffectForRequest::Diagnostics::URI: diagnostics URI helpers
//!
//! ## Contract
//!
//! - `ChangedURIKeysOf::Fn(&Value) -> Vec<String>`: returns the URI keys
//!   changed by an entries payload, deduplicated in order; accepts the vanilla
//!   `[uri, markers, isTruncated]` shape, Mountain's `[uri, markers]` shape and
//!   `{ uri, markers }` objects; entries whose URI cannot be parsed are skipped
//!   (the provider skips them too).
//! - `UriComponentsOf::Fn(&str) -> Value`: builds tagged URI components from a
//!   stored URI key, preserving query and fragment (unlike `parse::Fn`, which
//!   keeps them inside `path`).
//!
//! ## Limits
//!
//! - `ChangedURIKeysOf::Fn` skips an entry whose markers are neither null nor
//!   an array, matching the provider; `UriComponentsOf::Fn` falls back to
//!   `URI::parse::Fn` for an unparseable URL.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Changed URI key reader.
#[path = "URI/ChangedURIKeysOf.rs"]
pub mod ChangedURIKeysOf;

/// Tagged URI components builder.
#[path = "URI/UriComponentsOf.rs"]
pub mod UriComponentsOf;
