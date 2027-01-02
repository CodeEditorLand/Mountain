//! # LibraryMountain::IPC::SkyEmit::PayloadBytes::Measured: serialised size of `Payload`, for the `sky-emit` log line only

/// Serialised size of `Payload`, for the `sky-emit` log line only.
///
/// Compiled only where the number can reach a reader: the `trace` feature and
/// `debug_assertions` are both required, because the line it feeds is compiled
/// out otherwise. A build without both pays nothing - there is no formatting,
/// no allocation and no tag lookup, because this function is not in it.
#[cfg(all(feature = "trace", debug_assertions))]
pub(in crate::IPC::SkyEmit) fn Fn<P: Serialize>(Payload: &P) -> usize {
	match crate::IPC::DevLog::IsEnabled::Fn("sky-emit") {
		true => {
			serde_json::to_vec(Payload).map(|Vector| Vector.len()).unwrap_or(0)
		},

		false => 0,
	}
}

use serde::Serialize;
