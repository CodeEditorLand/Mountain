//! # Build::Reactor::Digest: SHA-256 content digests for the script reactor
//!
//! ## Contract
//!
//! - `Unit(<Extension>, <Source>) -> String`: the content digest of one script
//!   unit: format version, extension (`.ts` and `.cts` compile differently),
//!   transpiler source and source bytes.
//! - `Hex(<Bytes>) -> String`: lowercase SHA-256 hex, delegated to
//!   `Hosted::Digest::Bytes::Fn`; the reactor keeps no local SHA-256.
//!
//! ## Limits
//!
//! - The format tag and transpiler source are reactor policy; only the digest
//!   primitive is shared.

/// Format tag mixed into every unit digest. Bump it whenever the manifest
/// format or the reactor's output semantics change.
const FORMAT: &str = "land-script-reactor/1";

/// The transpiler source is part of every unit digest, so an edit to the OXC
/// pipeline or its options invalidates every cached unit without a manual
/// version bump.
const TRANSPILER: &str = include_str!("../Transpile.rs");

/// The content digest of one script unit: format version, extension (`.ts`
/// and `.cts` compile differently), transpiler source and source bytes.
pub(super) fn Unit(Extension: &str, Source: &[u8]) -> String {
	let mut Input = Vec::with_capacity(Source.len() + 128);

	Input.extend_from_slice(FORMAT.as_bytes());

	Input.push(0);

	Input.extend_from_slice(Extension.as_bytes());

	Input.push(0);

	Input.extend_from_slice(Hex(TRANSPILER.as_bytes()).as_bytes());

	Input.extend_from_slice(Source);

	Hex(&Input)
}

/// Lower-case hex SHA-256 of `Bytes`, delegated to the shared digest owner.
pub(super) fn Hex(Bytes: &[u8]) -> String { Hosted::Digest::Bytes::Fn(Bytes) }
