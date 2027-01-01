//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key::Derive::ComputeKey: derive key from machine id

/// Computes `SHA-256("Land-Encryption-v1" + machine_id)` through
/// `Hosted::Digest::Bytes`, or `None` when no machine id is available.
pub(in crate::IPC::WindServiceHandlers::Shared::Encryption::Key) fn Fn()

-> Option<[u8; 32]> {

	let Digest = Hosted::Digest::Bytes::Fn(
		format!("Land-Encryption-v1{}", super::ReadMachineID::Fn()?).as_bytes(),
	);

	let Decoded = Hosted::Hex::Decode::Fn(&Digest).ok()?;

	let mut Key = [0u8; 32];

	Key.copy_from_slice(&Decoded);

	Some(Key)
}
