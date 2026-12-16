//! Wall-clock nanoseconds since UNIX epoch. Used as the start
//! tick for OTLP spans and per-IPC latency measurements.

use std::time::{SystemTime, UNIX_EPOCH};


pub fn Fn() -> u64 {
	M!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		|> Map(|Each| Each.as_nanos() as u64)
		|> Default)
}
