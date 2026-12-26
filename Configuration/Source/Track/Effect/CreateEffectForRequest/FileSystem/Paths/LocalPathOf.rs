//! # LibraryMountain::Track::Effect::CreateEffectForRequest::FileSystem::Paths::LocalPathOf: wire-path converter
//!
//! ## Contract
//!
//! - `Fn(&str) -> PathBuf`: converts a wire path (bare path, `file:` URI or
//!   provider-scheme URI) to the path form the `Reader`/`Writer` trait impls
//!   take; non-`file` schemes stay verbatim so the provider bridge can forward
//!   them.
//!
//! ## Limits
//!
//! - Delegates the `file:` stripping to `StripFileURI`; no other normalization.

/// Converts a wire path (bare path, `file:` URI or provider-scheme URI) to the
/// path form the `Reader`/`Writer` trait impls take; non-`file` schemes stay
/// verbatim so the provider bridge can forward them.
#[inline]
pub(crate) fn Fn(Text:&str) -> std::path::PathBuf {

	std::path::PathBuf::from(StripFileURI(Text))
}

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape::StripFileURI::Fn as StripFileURI;
