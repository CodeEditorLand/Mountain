//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::ReadFrame: reads a `(header, body)` frame; a missing body byte decodes as `Undefined`

/// Reads a `(header, body)` frame; a missing body byte decodes as `Undefined`.
///
/// # Errors
///
/// Returns the `Deserialize` error for a malformed header or body.
pub fn Fn(Bytes: &[u8]) -> Result<(Value, Value), String> {
	let mut Pos = 0usize;

	let Header = Deserialize(Bytes, &mut Pos)?;

	Ok((
		Header,
		if Pos >= Bytes.len() {
			Value::Undefined
		} else {
			Deserialize(Bytes, &mut Pos)?
		},
	))
}

use crate::IPC::ChannelServer::VQL::{
	Codec::Deserialize::Fn as Deserialize,
	Model::Value::ModelValueEnum as Value,
};
