//! # Reporter::Update::Performance: recompute the metrics
//!
//! ## What this is
//!
//! Reads the server's connection stats and the report history, then overwrites
//! every field of the cached `PerformanceMetrics::Struct`.
//!
//! ## What it refuses
//!
//! - Metrics without a server: no handle is an error, not a zeroed snapshot.
//!
//! Implementation detail: `Rate`, `Average`, `Peak`, `Ratio`, `Utilization`,
//! `Memory` and `Processor` are read by `Fn` alone, so they stay here rather
//! than taking an address of their own.

use std::time::SystemTime;

use FactoryMacro::T;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, Struct},
		TauriIPCServer::ConnectionStats,
	},
	dev_log,
};

pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	let Server =
		Reporter.ipc_server.as_ref().ok_or("IPC Server not set".to_string())?;

	let Stats = T!(Server.get_connection_stats().await |> Default);

	let Rate = Rate(Reporter);

	let Average = Average(Reporter);

	let Peak = Peak(Reporter);

	let Ratio = Ratio();

	let Utilization = Utilization(&Stats);

	let Memory = Memory();

	let Processor = Processor();

	let Updated = T!(SystemTime::now()
		.duration_since(SystemTime::UNIX_EPOCH)
		|> Map(|Each| Each.as_millis() as u64)
		|> Default);

	let mut Metrics = match Reporter.performance_metrics.lock() {
		Ok(Guard) => Guard,

		Err(Error) => {
			return Err(format!(
				"Failed to access performance metrics: {}",
				Error
			));
		},
	};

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
	let History = match Read::History::Fn(Reporter) {
		Ok(History) => History,

		Err(_) => return 0.0,
	};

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

	let Span = if Recent.len() > 1 {
		let First = Recent.first().unwrap().timestamp;

		let Last = Recent.last().unwrap().timestamp;

		(Last - First) as f64 / 1000.0
	} else {
		1.0
	};

	Total as f64 / Span.max(1.0)
}

/// Mean processing time across the ten newest reports.
fn Average(Reporter:&Struct) -> f64 {
	let History = match Read::History::Fn(Reporter) {
		Ok(History) => History,

		Err(_) => return 0.0,
	};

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
	let History = match Read::History::Fn(Reporter) {
		Ok(History) => History,

		Err(_) => return 0.0,
	};

	History
		.iter()
		.flat_map(|Report| &Report.recent_messages)
		.map(|Message| Message.average_processing_time_ms)
		.fold(0.0, f64::max)
}

/// Compression ratio; the wire is not measured yet, so this is the placeholder
/// the report has always carried.
fn Ratio() -> f64 { 2.5 }

/// Share of the pool's connection slots in use.
fn Utilization(Stats:&ConnectionStats) -> f64 {
	if Stats.total_connections == 0 {
		return 0.0;
	}

	Stats.total_connections as f64 / Stats.max_connections as f64
}

/// Resident memory; not sampled yet, so this is the placeholder.
fn Memory() -> f64 { 50.0 }

/// Processor share; not sampled yet, so this is the placeholder.
fn Processor() -> f64 { 15.0 }
