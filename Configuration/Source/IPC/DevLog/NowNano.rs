//! Wall-clock nanoseconds since UNIX epoch. Used as the start
//! tick for OTLP spans and per-IPC latency measurements.

use std::time::{SystemTime, UNIX_EPOCH};

use FactoryMacro::T;

pub fn Fn() -> u64 {
	T!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		|> Map(|Each| Each.as_nanos() as u64)
		|> Default)
}
