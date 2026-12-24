//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ParseModelChangeBatches: extract ordered change batches
//!

/// Extracts ordered `(version, 1-based changes)` batches from a Sky payload.
///
/// Accepts either `{ changes }` (single batch, using the payload version) or
/// `{ batches: [{ changes, version }] }`. Returns `None` when the payload has
/// no usable delta, which makes the caller use the full-text path.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	Payload:&Value,

	Version:i64,
) -> Option<Vec<(i64, Vec<Value>)>> {
	if let Some(Batches) = Payload.get("batches").and_then(Value::as_array) {
		let mut Parsed = Vec::new();

		for Batch in Batches {
			let Changes = ParseModelChanges(Batch.get("changes")?)?;

			if Changes.is_empty() {
				continue;
			}

			Parsed.push((
				Batch.get("version").and_then(Value::as_i64).unwrap_or(Version),
				Changes,
			));
		}

		return match Parsed.is_empty() {
			true => None,

			false => Some(Parsed),
		};
	}

	let Changes = ParseModelChanges(Payload.get("changes")?)?;

	match Changes.is_empty() {
		true => None,

		false => Some(vec![(Version, Changes)]),
	}
}

use serde_json::Value;
use super::ParseModelChanges::Fn as ParseModelChanges;
