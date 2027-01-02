//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::ReadVarint: reads one 7-bit little-endian VQL varint at `*Pos`

/// Reads one 7-bit little-endian VQL varint at `*Pos`.
pub(in crate::IPC::ChannelServer::VQL) fn Fn(
	Bytes: &[u8],

	Pos: &mut usize,
) -> Result<u32, String> {
	let mut Value: u32 = 0;

	let mut Shift: u32 = 0;

	loop {
		let Byte = *Bytes
			.get(*Pos)
			.ok_or_else(|| "vql: truncated varint".to_string())?;

		*Pos += 1;

		Value |= ((Byte & 127) as u32) << Shift;

		if Byte & 128 == 0 {
			return Ok(Value);
		}

		Shift += 7;

		if Shift > 28 {
			return Err("vql: varint overflow".to_string());
		}
	}
}
