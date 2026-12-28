//! # LibraryMountain::IPC::ReactorDomainCommands::Decode::DecodedValue: one decoded argument value
//!
//! ## Contract
//!
//! - `Text(String)` carries a string or path argument in its string form.
//! - `JSON(Value)` carries a `JSON` argument verbatim.
//! - `Bool(bool)` carries a validated boolean flag; an optional non-bool value
//!   decodes as `false` to match the handlers' `Flagged` + `Default` reads.
//! - `Number(Number)` carries a validated JSON number.
//! - `Bytes(Vec<u8>)` carries a `Content` payload already decoded through
//!   `BufferBytes::Fn`.
//!
//! ## Limits
//!
//! - Only the shapes the descriptor table declares are produced.

/// A validated argument value produced by `DecodeArg::Fn`.
#[derive(Debug)]
pub enum Enum {

	/// String or path in string form.
	Text(String),

	/// JSON value carried verbatim.
	JSON(serde_json::Value),

	/// Decoded boolean flag.
	Bool(bool),

	/// Decoded JSON number.
	Number(serde_json::Number),

	/// Decoded file content bytes.
	Bytes(Vec<u8>),
}
