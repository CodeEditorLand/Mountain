//! # LibraryMountain::IPC::ReactorCommands::Decode::DecodedValue: one decoded argument value
//!
//! ## Contract
//!
//! - `Text(String)` carries a path or scalar argument in its string form.
//! - `Bytes(Vec<u8>)` carries a `Content` payload already decoded through
//!   `BufferBytes::Fn`.
//! - `Bool(bool)` carries a validated `Bool` flag; an optional non-bool value
//!   decodes as `false` to match the handlers' `Flagged` + `Default` reads.
//!
//! ## Limits
//!
//! - Only the shapes the descriptor table declares are produced.

/// A validated argument value produced by `DecodeArg::Fn`.
pub enum Enum {

	/// Path or scalar in string form.
	Text(String),

	/// Decoded file content bytes.
	Bytes(Vec<u8>),

	/// Decoded boolean flag.
	Bool(bool),
}
