//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::EmbeddedETag: embedded asset ETag
//!
//! ## Contract
//!
//! - `Fn(<CleanPath>, <Length>) -> String`: returns the weak ETag
//!   `W/"land-<version>-<length>"` for embedded asset bytes of `Length` bytes.
//!
//! ## Limits
//!
//! - The tag is derived from compile-time metadata (`CARGO_PKG_VERSION`) and
//!   the asset's byte length only; it does not hash or read the bytes.
//! - Embedded bytes are immutable for the lifetime of the process (they are
//!   compiled into the binary), so the tag never needs to change within a
//!   process; a rebuilt binary starts a new process with new bytes.
//! - Two assets of equal length share the tag; validators are per-URL, so this
//!   is not a collision. `Cache-Control: no-store` means a compliant client
//!   does not reuse the tag across requests anyway.

/// Compile-time tag prefix shared by every embedded asset ETag.
const TAG: &str = concat!("land-", env!("CARGO_PKG_VERSION"));

/// Weak ETag for embedded (asset_resolver) bytes: compile-time tag + length.
///
/// Embedded assets have no mtime. The former implementation hashed the bytes
/// with `DefaultHasher` on first request and memoized `W/"<hash>-<len>"` in a
/// process-wide `BBTreeMap`; that spent O(bytes) CPU and map memory to produce
/// a validator that `Cache-Control: no-store` responses never reuse. The
/// length-derived weak tag is O(1) to build and needs no memoization.
pub(super) fn Fn(_CleanPath: &str, Length: usize) -> String {
	format!("W/\"{TAG}-{Length:x}\"")
}
