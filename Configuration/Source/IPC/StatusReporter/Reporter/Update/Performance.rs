//! # LibraryMountain::IPC::StatusReporter::Reporter::Update::Performance: recompute the metrics
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>`: reads the server's connection stats
//!   and the report history, computes the seven performance figures and
//!   overwrites every field of the cached `PerformanceMetrics::Struct`,
//!   stamping `last_update`.
//! - Refuses a reporter without an attached IPC server (mechanism: `ok_or`
//!   returns `Err("IPC Server not set")`).
//! - Refuses a poisoned `performance_metrics` lock (mechanism: `Take_Ok`
//!   returns `Err("Failed to access performance metrics: ...")`).
//!
//! ## Limits
//!
//! - A failed `GetConnectionStats` call falls back to
//!   `ConnectionStats::default()`, so `connection_pool_utilization` reads `0.0`
//!   instead of erroring.
//! - `Rate` subtracts the newest timestamp from the oldest of the five newest
//!   reports, so the `u64` span underflows (debug panic, release wrap); the
//!   rate is not reliable.
//! - Memory and CPU are process-wide samples, not per-connection figures.
//!
//! Implementation detail: `Rate`, `Average`, `Peak`, `Ratio`, `Utilization`,
//! `Memory` and `Processor` are read by `Fn` alone, so they stay here rather
//! than taking an address of their own.

use std::time::SystemTime;


use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, Struct},
		TauriIPCServer::Connection::ConnectionStats::Struct as ConnectionStats,
	},
	dev_log,
};









/// Recomputes every cached performance metric from the server stats and report
/// history.
///
/// # Errors
/// Returns a string error when no IPC server is attached or the
/// `performance_metrics` lock is poisoned.
pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	let Server =
		Reporter.ipc_server.as_ref().ok_or("IPC Server not set".to_string())?;

	let Stats = M!(Server.GetConnectionStats().await |> Default);

	let Rate = Rate::Fn(Reporter);

	let Average = Average::Fn(Reporter);

	let Peak = Peak::Fn(Reporter);

	let Ratio = Ratio::Fn();

	let Utilization = Utilization::Fn(&Stats);

	let Memory = Memory::Fn();

	let Processor = Processor::Fn();

	let Updated = M!(SystemTime::now()
		.duration_since(SystemTime::UNIX_EPOCH)
		|> Map(|Each| Each.as_millis() as u64)
		|> Default);

	let mut Metrics =
		M!(Take_Ok(Reporter.performance_metrics.lock(), Guard, Error, {
			return Err(format!(
				"Failed to access performance metrics: {}",
				Error
			));
		}));

	Metrics.messages_per_second = Rate;

	Metrics.average_latency_ms = Average;

	Metrics.peak_latency_ms = Peak;

	Metrics.compression_ratio = Ratio;

	Metrics.connection_pool_utilization = Utilization;

	Metrics.memory_usage_mb = Memory;

	Metrics.cpu_usage_percent = Processor;

	Metrics.last_update = Updated;

	dev_log!(
		"lifecycle",
		"[StatusReporter] Performance metrics updated: {:.2} msg/s, {:.2}ms \
		 latency",
		Metrics.messages_per_second,
		Metrics.average_latency_ms
	);

	Ok(())
}

pub mod Rate;

pub mod Average;

pub mod Peak;

pub mod Ratio;

pub mod Utilization;

pub mod Memory;

pub mod Processor;
