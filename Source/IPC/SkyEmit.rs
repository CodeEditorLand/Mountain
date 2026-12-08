//! # SkyEmit
//!
//! Wrapper over `tauri::Emitter::emit(channel, payload)` that logs every
//! Mountain -> Wind/Sky emit under the `sky-emit` DevLog tag. Drop-in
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
//! ## When `bytes` is measured
//!
//! Measuring a payload serialises it a second time, so it is paid for only
//! when a consumer of the number exists. Three conditions must all hold:
//!
//! 1. the `trace` feature is enabled at compile time;
//! 2. the build has `debug_assertions`, because the line it feeds is compiled
//!    out of release builds;
//! 3. the `sky-emit` tag is selected in `Trace`.
//!
//! Where the first two do not hold, the measurement is not compiled at all and
//! `PayloadBytes` is a constant `0` - the payload is serialised exactly once,
//! by the transport. Where they hold but the tag is not selected, the
//! measurement is compiled and returns `0` before serialising anything.
//!
//! `bytes=0` therefore means "not measured", never "an empty payload". A typed
//! measurement that distinguishes an unavailable sample from a measured zero
//! is a later change; this file keeps the display sentinel for compatibility.
//!
//! ## Tag filtering
//!
//! `Trace=sky-emit tail -f Mountain.dev.log` shows the stream on
//! its own so you can audit exactly which channels are being emitted,
//! in what order, and with what payload size - without re-running or
//! adding ad-hoc prints.
//! Implementation detail: `EmitMeasured` is read by `LogSkyEmit` alone, and
//! `PayloadBytes` exists twice on purpose - a measuring body under
//! `feature = "trace"` + `debug_assertions` and a no-op stub otherwise - so the
//! pair is one subject in two build configurations, not two definitions.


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
/// Compiled only where the number can reach a reader: the `trace` feature and
/// `debug_assertions` are both required, because the line it feeds is compiled
/// out otherwise. A build without both pays nothing - there is no formatting,
/// no allocation and no tag lookup, because this function is not in it.
#[cfg(all(feature = "trace", debug_assertions))]
fn PayloadBytes<P:Serialize>(Payload:&P) -> usize {
	match crate::IPC::DevLog::IsEnabled::Fn("sky-emit") {
		true => {
			serde_json::to_vec(Payload).map(|Vector| Vector.len()).unwrap_or(0)
		},

		false => 0,
	}
}

/// Serialised size of `Payload`, where measurement is not compiled.
///
/// The payload is still borrowed so call sites do not change shape, and the
/// body performs nothing: this is the construction where no consumer of the
/// number exists.
#[cfg(not(all(feature = "trace", debug_assertions)))]
fn PayloadBytes<P:Serialize>(Payload:&P) -> usize {
	let _ = Payload;

	0
}

#[cfg(test)]
mod Test {

	use std::sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	};

	use serde_json::json;

	use super::*;

	/// A payload that counts its own serialisations.
	///
	/// The counter is owned by the fixture rather than shared by the module, so
	/// two tests running in one process cannot read each other's count.
	#[derive(Clone)]
	struct CountedPayload {
		/// The value the payload serialises.
		Value:u32,

		/// How many times this payload has been serialised.
		Serialisations:Arc<AtomicUsize>,
	}

	impl Serialize for CountedPayload {
		fn serialize<S:serde::Serializer>(
			&self,

			Serializer:S,
		) -> Result<S::Ok, S::Error> {
			self.Serialisations.fetch_add(1, Ordering::SeqCst);

			self.Value.serialize(Serializer)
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

	/// One emission serialises the payload once - for the transport. The
	/// measurement behind the `sky-emit` line is a second serialisation, and it
	/// is paid for only when the tag is selected; this fixture asserts the
	/// unselected construction, so it also asserts its own precondition.
	#[test]
	fn one_emission_serialises_the_payload_once() {
		assert!(
			!crate::IPC::DevLog::IsEnabled::Fn("sky-emit"),
			"run with Trace unset: this fixture asserts the unselected \
			 construction"
		);

		let Serialisations = Arc::new(AtomicUsize::new(0));

		let Payload =
			CountedPayload { Value:7, Serialisations:Serialisations.clone() };

		EmitMeasured("sky://test/payload", Payload, MockEmit).unwrap();

		assert_eq!(
			Serialisations.load(Ordering::SeqCst),
			1,
			"only the transport serialises; measurement is unselected"
		);
	}

	/// A compiled measurement whose tag is not selected returns before
	/// serialising anything.
	#[cfg(all(feature = "trace", debug_assertions))]
	#[test]
	fn unselected_tag_measures_nothing() {
		assert!(
			!crate::IPC::DevLog::IsEnabled::Fn("sky-emit"),
			"run with Trace unset: this fixture asserts the unselected \
			 construction"
		);

		let Serialisations = Arc::new(AtomicUsize::new(0));

		let Payload =
			CountedPayload { Value:7, Serialisations:Serialisations.clone() };

		assert_eq!(PayloadBytes(&Payload), 0);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 0);
	}

	/// A selected measurement serialises once and reports the JSON length.
	///
	/// The tag list is cached in a `OnceLock`, so selection cannot be changed
	/// inside a running test process. This fixture therefore runs only in a
	/// process started with `Trace=sky-emit`:
	/// `Trace=sky-emit cargo test -p Mountain --features trace IPC::SkyEmit --
	/// --ignored`.
	#[cfg(all(feature = "trace", debug_assertions))]
	#[test]
	#[ignore = "requires Trace=sky-emit in the test process"]
	fn selected_tag_measures_once() {
		assert!(crate::IPC::DevLog::IsEnabled::Fn("sky-emit"));

		assert_eq!(PayloadBytes(&json!({ "a": 1 })), 7);

		let Serialisations = Arc::new(AtomicUsize::new(0));

		let Payload =
			CountedPayload { Value:7, Serialisations:Serialisations.clone() };

		assert_eq!(PayloadBytes(&Payload), 1);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 1);
	}

	/// Where measurement is not compiled, it costs nothing and reports `0`.
	#[cfg(not(all(feature = "trace", debug_assertions)))]
	#[test]
	fn measurement_is_not_compiled() {
		let Serialisations = Arc::new(AtomicUsize::new(0));

		let Payload =
			CountedPayload { Value:7, Serialisations:Serialisations.clone() };

		assert_eq!(PayloadBytes(&Payload), 0);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 0);
	}
}
