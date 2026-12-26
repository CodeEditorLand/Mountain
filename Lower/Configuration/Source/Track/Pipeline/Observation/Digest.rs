//! # Track::Pipeline::Observation::Digest: the SHA-256 of one file's contents, lowercase hex.

/// The SHA-256 of one file's contents, lowercase hex.
pub(crate) fn Fn(Bytes:&[u8]) -> String {

	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	use sha2::{Digest as _, Sha256};

	hex::encode(Hasher.finalize())
}
