//! # LibraryMountain::Binary::Build::Builder::LoggingPlugin::CompressTarget: target compression
//!
//! ## Contract
//!
//! - `Fn(&str) -> &str`: compresses a Rust module target path to its final `::`
//!   segment.
//!
//! ## Limits
//!
//! - Returns the input unchanged when it contains no `::`.

/// Compress a Rust module target path to its final segment.
///
/// `D::Binary::Main::Entry` → `Entry`
/// `D::Environment::StorageProvider` → `StorageProvider`
pub(super) fn Fn(Target: &str) -> &str {
	Target.rsplit("::").next().unwrap_or(Target)
}
