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
		TauriIPCServer::ConnectionStats,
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

	let Rate = Rate(Reporter);

	let Average = Average(Reporter);

	let Peak = Peak(Reporter);

	let Ratio = Ratio();

	let Utilization = Utilization(&Stats);

	let Memory = Memory();

	let Processor = Processor();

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

/// Messages per second across the five newest reports.
fn Rate(Reporter:&Struct) -> f64 {

	let History =
		M!(Take_Ok_Or(Read::History::Fn(Reporter), History, _, return 0.0));

	if History.len() < 2 {
		return 0.0;
	}

	let Recent:Vec<&crate::IPC::StatusReporter::IPCStatusReport::Struct> =
		History.iter().rev().take(5).collect();

	let Total:u32 = Recent
		.iter()
		.map(|Report| {
			Report
				.recent_messages
				.iter()
				.map(|Message| Message.message_count)
				.sum::<u32>()
		})
		.sum();

	let Span = match (Recent.first(), Recent.last()) {
		(Some(First), Some(Last)) => {
			(Last.timestamp - First.timestamp) as f64 / 1000.0
		},

		_ => 1.0,
	};

	Total as f64 / Span.max(1.0)
}

/// Mean processing time across the ten newest reports.
fn Average(Reporter:&Struct) -> f64 {

	let History =
		M!(Take_Ok_Or(Read::History::Fn(Reporter), History, _, return 0.0));

	if History.is_empty() {
		return 0.0;
	}

	let Recent:Vec<&crate::IPC::StatusReporter::IPCStatusReport::Struct> =
		History.iter().rev().take(10).collect();

	let Total:f64 = Recent
		.iter()
		.flat_map(|Report| &Report.recent_messages)
		.map(|Message| Message.average_processing_time_ms)
		.sum();

	let Count =
		Recent.iter().flat_map(|Report| &Report.recent_messages).count();

	Total / Count.max(1) as f64
}

/// Slowest processing time in the whole ring.
fn Peak(Reporter:&Struct) -> f64 {

	let History =
		M!(Take_Ok_Or(Read::History::Fn(Reporter), History, _, return 0.0));

	History
		.iter()
		.flat_map(|Report| &Report.recent_messages)
		.map(|Message| Message.average_processing_time_ms)
		.fold(0.0, f64::max)
}

/// Aggregate gzip ratio over every compressed IPC batch; `1.0` when nothing
/// has been compressed yet.
fn Ratio() -> f64 { crate::IPC::TauriIPCServer::CompressionRatio() }

/// Share of the pool's connection slots in use.
fn Utilization(Stats:&ConnectionStats) -> f64 {

	if Stats.total_connections == 0 {
		return 0.0;
	}

	Stats.total_connections as f64 / Stats.max_connections as f64
}

/// Resident memory of the Mountain process, in megabytes.
fn Memory() -> f64 {

	crate::Environment::Utility::ProcessMetrics::ResidentMegabytes()
}

/// CPU share of the Mountain process, as a percentage.
fn Processor() -> f64 {

	crate::Environment::Utility::ProcessMetrics::CPUPercent()
}
