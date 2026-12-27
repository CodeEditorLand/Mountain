//! # Track::Pipeline::Observation::Digest: the SHA-256 of one file's contents, lowercase hex.

/// The SHA-256 of one file's contents, lowercase hex.
pub(crate) fn Fn(Bytes:&[u8]) -> String {
	Hosted::Digest::Bytes::Fn(Bytes)
}
