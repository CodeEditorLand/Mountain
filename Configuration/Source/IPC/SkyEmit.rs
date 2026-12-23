//! # LibraryMountain::IPC::SkyEmit: logged renderer emit wrapper
//!
//! ## Contract
//!
//! - `LogSkyEmit(Handle, Channel, Payload) -> Result<(), String>`: serialises
//!   `Payload` to JSON, emits it on `Channel` through the renderer transport
//!   port (`Transport::RendererAdapter::Emit_On`) and logs an ok/fail line
//!   under the `sky-emit` tag.
//! - `MUST` return the transport error text unchanged.
//! - `PayloadBytes` measures the serialised size only when the `trace` feature,
//!   `debug_assertions` and the `sky-emit` tag all hold; otherwise it returns
//!   `0` without serialising.
//! - `MUST NOT` serialise the payload for measurement when the `sky-emit` tag
//!   is not selected.
//!
//! ## Limits
//!
//! - Log lines are subject to `dev_log!` gating and are not emitted in release
//!   builds.
//! - The payload is serialised to a JSON `Value` once at the port boundary; the
//!   transport then emits that value (the Tauri wire form is unchanged).
//! - `bytes=0` means "not measured" or a failed/empty measurement; the value
//!   cannot distinguish them.
//! - The measurement is a second serialisation of the payload when compiled and
//!   selected; it is not cached.

use serde::Serialize;
use tauri::AppHandle;

use crate::{Transport::RendererAdapter::Emit_On, dev_log};

/// Emit a tagged log line around any renderer emit. Returns
/// the transport error text so callers using
/// `let _ = ...` / `?` / `if let Err(e) = ...` keep their existing shape.
///
/// # Errors
/// Returns the error produced by the renderer transport unchanged.
pub fn LogSkyEmit<R:tauri::Runtime, P:Serialize + Clone>(
	Handle:&AppHandle<R>,

	Channel:&str,

	Payload:P,
) -> Result<(), String> {
	EmitMeasured(Channel, Payload, |Channel, Payload| {
		let Value = serde_json::to_value(&Payload)
			.map_err(|Error| Error.to_string())?;

		Emit_On(Handle, Channel, Value)
	})
}

/// Measure, emit, then log - the body of [`LogSkyEmit`].
///
/// The emit is a closure rather than a handle because the transport is
/// swappable: the counting test in this file stands in for the transport
/// and records what a real emit costs.
fn EmitMeasured<P, E>(Channel:&str, Payload:P, Emit:E) -> Result<(), String>
where
	P: Serialize,
	E: FnOnce(&str, P) -> Result<(), String>, {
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
	//! Tests prove the unselected measurement path never serialises, a compiled
	//! selected path serialises once, and builds without measurement cost
	//! nothing; they refuse to test tag selection without `Trace=sky-emit` in
	//! the process because selection is cached in a `OnceLock`.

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

	/// Stand-in for the transport emit. A real emit serialises the payload
	/// exactly once, so the mock does the same and the count is the
	/// emission's own cost.
	fn MockEmit(Channel:&str, Payload:CountedPayload) -> Result<(), String> {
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

		EmitMeasured(
			"sky://test/payload",
			CountedPayload { Serialisations:Serialisations.clone(), Value:7 },
			MockEmit,
		)
		.unwrap();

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

		assert_eq!(
			PayloadBytes(&CountedPayload {
				Serialisations:Serialisations.clone(),
				Value:7
			}),
			0
		);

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

		assert_eq!(
			PayloadBytes(&CountedPayload {
				Serialisations:Serialisations.clone(),
				Value:7
			}),
			1
		);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 1);
	}

	/// Where measurement is not compiled, it costs nothing and reports `0`.
	#[cfg(not(all(feature = "trace", debug_assertions)))]
	#[test]
	fn measurement_is_not_compiled() {
		let Serialisations = Arc::new(AtomicUsize::new(0));

		assert_eq!(
			PayloadBytes(&CountedPayload {
				Serialisations:Serialisations.clone(),
				Value:7
			}),
			0
		);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 0);
	}
}
