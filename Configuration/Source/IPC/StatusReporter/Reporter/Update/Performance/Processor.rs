


/// CPU share of the Mountain process, as a percentage.
pub(in crate::IPC::StatusReporter::Reporter::Update::Performance) fn Fn() -> f64 {
	crate::Environment::Utility::ProcessMetrics::CPUPercent::Fn()
}

use std::time::SystemTime;


use crate::{
	IPC::{
		StatusReporter::Reporter::{Read, Struct},
		TauriIPCServer::Connection::ConnectionStats::Struct as ConnectionStats,
	},
	dev_log,
};
