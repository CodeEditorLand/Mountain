//! # LibraryMountain::IPC::SkyEmit::PayloadBytes::Stub: serialised size of `Payload`, where measurement is not compiled

/// Serialised size of `Payload`, where measurement is not compiled.
///
/// The payload is still borrowed so call sites do not change shape, and the
/// body performs nothing: this is the construction where no consumer of the
/// number exists.
#[cfg(not(all(feature = "trace", debug_assertions)))]
pub(in crate::IPC::SkyEmit) fn Fn<P: Serialize>(Payload: &P) -> usize {
	let _ = Payload;

	0
}

use serde::Serialize;
