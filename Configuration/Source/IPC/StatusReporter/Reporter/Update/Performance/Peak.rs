/// Slowest processing time in the whole ring.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn(
	Reporter:&Struct,
) -> f64 {

	let History =
		M!(Take_Ok_Or(Read::History::Fn(Reporter), History, _, return 0.0));

	History
		.iter()
		.flat_map(|Report| &Report.recent_messages)
		.map(|Message| Message.average_processing_time_ms)
		.fold(0.0, f64::max)
}

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, Struct},
		TauriIPCServer::Connection::ConnectionStats::Struct as ConnectionStats,
	},
	dev_log,
};
