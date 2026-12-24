
/// Measure, emit, then log - the body of [`LogSkyEmit`].
///
/// The emit is a closure rather than a handle because the transport is
/// swappable: the counting test in this file stands in for the transport
/// and records what a real emit costs.
pub(in crate::IPC::SkyEmit) fn Fn<P, E>(Channel:&str, Payload:P, Emit:E) -> Result<(), String>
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

use serde::Serialize;

use crate::dev_log;

use crate::IPC::SkyEmit::PayloadBytes::Fn as PayloadBytes;
