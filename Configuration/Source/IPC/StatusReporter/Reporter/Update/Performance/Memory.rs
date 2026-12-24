


/// Resident memory of the Mountain process, in megabytes.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn() -> f64 {
	crate::Environment::Utility::ProcessMetrics::ResidentMegabytes::Fn()
}

use std::time::SystemTime;


use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, Struct},
		TauriIPCServer::Connection::ConnectionStats::Struct as ConnectionStats,
	},
	dev_log,
};
