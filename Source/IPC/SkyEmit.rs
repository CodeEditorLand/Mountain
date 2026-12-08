//! # SkyEmit
//!
//! Wrapper over `tauri::Emitter::emit(channel, payload)` that logs every
//! Mountain → Wind/Sky emit under the `sky-emit` DevLog tag. Drop-in
//! replacement for `handle.emit(channel, payload)` at any call site that
//! benefits from per-channel traffic instrumentation.
//!
//! ## When to use
//!
//! Prefer `LogSkyEmit` over bare `emit` for any `sky://...` channel the
//! user might want to audit. The existing ~50+ emit sites remain
//! compatible - convert them incrementally as you touch nearby code.
//!
//! ## Output shape
//!
//! Each successful emit produces:
//!
//! ```text
//! [DEV:SKY-EMIT] [SkyEmit] ok channel=sky://tree-view/create bytes=64
//! ```
//!
//! Failures produce:
//!
//! ```text
//! [DEV:SKY-EMIT] [SkyEmit] fail channel=sky://... bytes=64 error=<reason>
//! ```
//!
//! `bytes` is `0` unless the `trace` feature is on: measuring it means
//! serialising the payload a second time, for a log line that release
//! builds compile out. Build with `--features trace` to get real sizes.
//!
//! ## Tag filtering
//!
//! `Trace=sky-emit tail -f Mountain.dev.log` shows the stream on
//! its own so you can audit exactly which channels are being emitted,
//! in what order, and with what payload size - without re-running or
//! adding ad-hoc prints.

use serde::Serialize;
use tauri::Emitter;

use crate::dev_log;

/// Emit a tagged log line around any `ApplicationHandle::emit`. Returns
/// the same `Result` as the underlying emit so callers using
/// `let _ = ...` / `?` / `if let Err(e) = ...` keep their existing shape.
pub fn LogSkyEmit<R:tauri::Runtime, P:Serialize + Clone>(
	Handle:&impl Emitter<R>,

	Channel:&str,

	Payload:P,
) -> tauri::Result<()> {
	EmitMeasured(Channel, Payload, |Channel, Payload| {
		Handle.emit(Channel, Payload)
	})
}

/// Measure, emit, then log - the body of [`LogSkyEmit`].
///
/// The emit is a closure rather than an `&impl Emitter<R>` because
/// `tauri::Emitter` is sealed: it has no implementation a test can
/// supply, so the counting test in this file stands in for the handle
/// and records what a real emit costs.
fn EmitMeasured<P, E>(Channel:&str, Payload:P, Emit:E) -> tauri::Result<()>
where
	P: Serialize,
	E: FnOnce(&str, P) -> tauri::Result<()>, {
	let Bytes = PayloadBytes(&Payload);

	match Emit(Channel, Payload) {
		Ok(()) => {
			dev_log!(
				"sky-emit",
				"[SkyEmit] ok channel={} bytes={}",
				Channel,
				Bytes
			);

			Ok(())
		},

		Err(Error) => {
			dev_log!(
				"sky-emit",
				"[SkyEmit] fail channel={} bytes={} error={}",
				Channel,
				Bytes,
				Error
			);

			Err(Error)
		},
	}
}

/// Serialised size of `Payload`, for the `sky-emit` log line only.
///
/// Measuring serialises the payload a second time, and the line it feeds
/// is gated on `cfg!(debug_assertions)` inside `dev_log!` - so release
/// builds pay that serialisation for a line that does not exist. Under
/// `trace` this is the JSON length; otherwise it is `0` and the payload
/// is serialised exactly once, by the emit itself.
fn PayloadBytes<P:Serialize>(Payload:&P) -> usize {
	#[cfg(not(feature = "trace"))]
	let _ = Payload;

	#[cfg(feature = "trace")]
	let Bytes =
		serde_json::to_vec(Payload).map(|Vector| Vector.len()).unwrap_or(0);

	#[cfg(not(feature = "trace"))]
	let Bytes = 0usize;

	Bytes
}

#[cfg(test)]
mod tests {

	use std::sync::atomic::{AtomicUsize, Ordering};

	use serde_json::json;

	use super::*;

	/// `Serialize::serialize` calls made through [`CountedPayload`].
	static Serialisations:AtomicUsize = AtomicUsize::new(0);

	/// A payload that counts how often it is serialised. Counting the
	/// `Serialize` call itself - not a call to `to_vec` or `to_value` -
	/// catches every route into a second serialisation.
	#[derive(Clone)]
	struct CountedPayload(u32);

	impl Serialize for CountedPayload {
		fn serialize<S:serde::Serializer>(
			&self,
			Serializer:S,
		) -> Result<S::Ok, S::Error> {
			Serialisations.fetch_add(1, Ordering::SeqCst);

			self.0.serialize(Serializer)
		}
	}

	/// Stand-in for `tauri::Emitter::emit`, which is sealed. A real emit
	/// serialises the payload exactly once (`EmitPayload::Serialize`), so
	/// the mock does the same and the count is the emission's own cost.
	fn MockEmit(Channel:&str, Payload:CountedPayload) -> tauri::Result<()> {
		assert_eq!(Channel, "sky://test/payload");

		serde_json::to_value(&Payload)
			.expect("mock emit serialises the payload");

		Ok(())
	}

	#[cfg(feature = "trace")]
	const ExpectedSerialisations:usize = 2;

	#[cfg(not(feature = "trace"))]
	const ExpectedSerialisations:usize = 1;

	/// One emission serialises the payload once - for the emit. The
	/// measurement behind the `sky-emit` log line is a second
	/// serialisation, paid for only under `trace`.
	#[test]
	fn one_emission_serialises_the_payload_once() {
		Serialisations.store(0, Ordering::SeqCst);

		EmitMeasured("sky://test/payload", CountedPayload(7), MockEmit)
			.unwrap();

		let Count = Serialisations.load(Ordering::SeqCst);

		println!("serialisations={} trace={}", Count, cfg!(feature = "trace"));

		assert_eq!(
			Count,
			ExpectedSerialisations,
			"payload serialisations per emission with trace={}",
			cfg!(feature = "trace")
		);
	}

	/// With `trace` on, the log line's byte count is the real JSON length.
	#[cfg(feature = "trace")]
	#[test]
	fn measurement_is_the_json_length() {
		assert_eq!(PayloadBytes(&json!({ "a": 1 })), 7);
	}

	/// With `trace` off, measuring costs nothing and reports `0`, so the
	/// payload is never serialised for a line release builds drop.
	#[cfg(not(feature = "trace"))]
	#[test]
	fn measurement_is_free_without_the_trace_feature() {
		Serialisations.store(0, Ordering::SeqCst);

		assert_eq!(PayloadBytes(&CountedPayload(7)), 0);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 0);
	}
}
