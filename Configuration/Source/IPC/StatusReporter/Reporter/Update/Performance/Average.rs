/// Mean processing time across the ten newest reports.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn(
	Reporter:&Struct,
) -> f64 {

	let History =
		M!(Take_Ok_Or(Read::History::Fn(Reporter), History, _, return 0.0));

	if History.is_empty() {
		return 0.0;
	}

	let Recent:Vec<
		&crate::IPC::StatusReporter::Report::IPCStatusReport::Struct,

	> = History.iter().rev().take(10).collect();

	let Total:f64 = Recent
		.iter()
		.flat_map(|Report| &Report.recent_messages)
		.map(|Message| Message.average_processing_time_ms)
		.sum();

	let Count =
		Recent.iter().flat_map(|Report| &Report.recent_messages).count();

	Total / Count.max(1) as f64
}

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, Struct},
		TauriIPCServer::Connection::ConnectionStats::Struct as ConnectionStats,
	},
	dev_log,
};
