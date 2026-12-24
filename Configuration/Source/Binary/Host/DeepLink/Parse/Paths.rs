//! # LibraryMountain::Binary::Host::DeepLink::Parse::Paths: path predicates and absolutisation
//!
//! Router for URI/path classification and relative-path absolutisation; each
//! child owns one leaf.

/// Convert relative path arguments to absolute paths before forwarding.
#[path = "Absolutize.rs"]
pub mod Absolutize;

/// Absolutise one token when it is a relative, path-shaped value.
#[path = "AbsolutizeValue.rs"]
pub mod AbsolutizeValue;

/// Whether a token carries a valid `scheme://` prefix.
#[path = "IsUri.rs"]
pub mod IsUri;

/// Whether a token looks like a filesystem path.
#[path = "LooksLikePath.rs"]
pub mod LooksLikePath;
