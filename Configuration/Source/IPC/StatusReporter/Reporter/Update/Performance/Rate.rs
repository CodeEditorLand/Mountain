//! # LibraryMountain::IPC::StatusReporter::Reporter::Update::Performance::Rate: messages per second across the five newest reports

/// Messages per second across the five newest reports.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn(
	Reporter: &StatusReporterReporter,
) -> f64 {
	let History =
		M!(Take_Ok_Or(Read::History::Fn(Reporter), History, _, return 0.0));

	if History.len() < 2 {
		return 0.0;
	}

	let Recent:Vec<
		&crate::IPC::StatusReporter::Report::IPCStatusReport::ReportIPCStatusReport,

	> = History.iter().rev().take(5).collect();

	let Total: u32 = Recent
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

use std::time::SystemTime;

use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, StatusReporterReporter},
		TauriIPCServer::Connection::ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	},
	dev_log,
};
