//! # IPC Status Reporter aggregator
//!
//! Shared state behind the `mountain_*` status commands: the IPC server
//! handle, the last-100 status-history ring, the error counter, and the
//! performance / health / service-registry snapshots `ReportToSky` emits on
//! an interval.
//!
//! The struct and its constructor are this family's entry answer; every
//! operation on it is a relation in `Reporter/`, one definition per file.
//! Fields stay `pub(super)` so those relations read and write the state
//! directly - a getter per field would be a second address for a definition
//! that already has one.

use std::{
	collections::{HashMap, HashSet},
	sync::{Arc, Mutex},
	time::SystemTime,
};

use FactoryMacro::T;
use tokio::sync::RwLock;

use crate::{
	IPC::StatusReporter::{
		HealthMonitor::Struct as HealthMonitor,
		IPCStatusReport::Struct as IPCStatusReport,
		PerformanceMetrics::Struct as PerformanceMetrics,
		ServiceRegistry::Struct as ServiceRegistry,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

pub mod Alert {

	pub mod Threshold;
}

pub mod Attempt {

	pub mod Recovery;
}

pub mod Check {

	pub mod Health;
}

pub mod Clone;

pub mod Discover {

	pub mod Service;
}

pub mod Emit {

	pub mod Alert;

	pub mod Report;
}

pub mod Generate {

	pub mod Report;
}

pub mod Read {

	pub mod Health;

	pub mod History;

	pub mod Performance;

	pub mod Registry;

	pub mod Service;

	pub mod Start;
}

pub mod Record {

	pub mod Error;
}

pub mod Set {

	pub mod Server;
}

pub mod Start {

	pub mod Discovery;

	pub mod Report;
}

pub mod Update {

	pub mod Performance;
}

/// `IPC` status aggregator handed to the `mountain_*` status commands.
pub struct Struct {
	pub(super) runtime:Arc<ApplicationRunTime>,

	pub(super) ipc_server:
		Option<Arc<crate::IPC::TauriIPCServer::TauriIPCServer>>,

	pub(super) status_history:Arc<Mutex<Vec<IPCStatusReport>>>,

	pub(super) start_time:SystemTime,

	pub(super) error_count:Arc<Mutex<u32>>,

	pub(super) performance_metrics:Arc<Mutex<PerformanceMetrics>>,

	pub(super) health_monitor:Arc<Mutex<HealthMonitor>>,

	pub(super) service_registry:Arc<RwLock<ServiceRegistry>>,

	pub(super) discovered_services:Arc<RwLock<HashSet<String>>>,
}

impl Struct {
	/// Build the reporter with empty counters, a 100 health score and a 30s
	/// discovery interval; the IPC server handle is attached later by
	/// `Reporter::Set::Server`.
	pub fn Fn(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Creating IPC status reporter");

		Self {
			runtime,

			ipc_server:None,

			status_history:Arc::new(Mutex::new(Vec::new())),

			start_time:SystemTime::now(),

			error_count:Arc::new(Mutex::new(0)),

			performance_metrics:Arc::new(Mutex::new(PerformanceMetrics {
				messages_per_second:0.0,
				average_latency_ms:0.0,
				peak_latency_ms:0.0,
				compression_ratio:1.0,
				connection_pool_utilization:0.0,
				memory_usage_mb:0.0,
				cpu_usage_percent:0.0,
				last_update:T!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
			})),

			health_monitor:Arc::new(Mutex::new(HealthMonitor {
				health_score:100.0,
				last_health_check:T!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				issues_detected:Vec::new(),
				recovery_attempts:0,
			})),

			service_registry:Arc::new(RwLock::new(ServiceRegistry {
				services:HashMap::new(),
				last_discovery:T!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				discovery_interval:30000,
			})),

			discovered_services:Arc::new(RwLock::new(HashSet::new())),
		}
	}
}
