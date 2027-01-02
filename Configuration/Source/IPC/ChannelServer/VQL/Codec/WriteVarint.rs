//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::WriteVarint: appends the 7-bit little-endian VQL varint for `Value` to `Out`

/// Appends the 7-bit little-endian VQL varint for `Value` to `Out`.
pub(in crate::IPC::ChannelServer::VQL) fn Fn(Out: &mut Vec<u8>, Value: u32) {
	if Value == 0 {
		Out.push(0);

		return;
	}

	let mut Remaining = Value;

	while Remaining != 0 {
		let mut Byte = (Remaining & 127) as u8;

		Remaining >>= 7;

		if Remaining > 0 {
			Byte |= 128;
		}

		Out.push(Byte);
	}
}
