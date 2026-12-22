//! # LibraryMountain::IPC::StatusReporter::Reporter: shared reporter state
//!
//! ## Contract
//!
//! - Declares the relation modules under `Reporter` (`Alert`, `Attempt`,
//!   `Check`, `Clone`, `Discover`, `Emit`, `Generate`, `Read`, `Record`, `Set`,
//!   `Start`, `Update`) and the shared state `Struct`.
//! - `Struct::Fn(runtime) -> Struct`: builds the reporter with empty history,
//!   counters and discovered-service set, `health_score` 100.0,
//!   `compression_ratio` 1.0, `discovery_interval` 30000 ms and all three
//!   timestamps set to now; `ipc_server` starts as `None`.
//! - `MUST` share mutable state through the `Arc<Mutex<_>>` / `Arc<RwLock<_>>`
//!   / `Arc<AtomicU32>` fields so cloned handles observe the same reporter.
//!
//! ## Limits
//!
//! - The constructor does not attach an IPC server (`Reporter::Set::Server`
//!   does), spawn loops or register app state.
//! - Relation modules own every operation; this file only declares them and
//!   holds the fields.

use std::{
	collections::{HashMap, HashSet},
	sync::{Arc, Mutex, atomic::AtomicU32},
	time::SystemTime,
};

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

/// Shared `IPC` status aggregator handed to the `mountain_*` status commands.
pub struct Struct {

	/// Application runtime used to reach the Tauri application handle.
	pub(super) runtime:Arc<ApplicationRunTime>,

	/// Attached IPC server handle; `None` until `Reporter::Set::Server`
	/// writes it.
	pub(super) ipc_server:
		Option<Arc<crate::IPC::TauriIPCServer::TauriIPCServer>>,

	/// Generated reports, oldest first, capped at 100 by
	/// `Reporter::Generate::Report`.
	pub(super) status_history:Arc<Mutex<Vec<IPCStatusReport>>>,

	/// Process-relative instant every uptime is measured from.
	pub(super) start_time:SystemTime,

	/// Cumulative failed-operation counter. Atomic: every failure only
	/// increments it, so a lock would serialise unrelated error paths.
	pub(super) error_count:Arc<AtomicU32>,

	/// Cached performance snapshot.
	pub(super) performance_metrics:Arc<Mutex<PerformanceMetrics>>,

	/// Cached health snapshot.
	pub(super) health_monitor:Arc<Mutex<HealthMonitor>>,

	/// Discovered service registry and discovery schedule.
	pub(super) service_registry:Arc<RwLock<ServiceRegistry>>,

	/// Names of services found by discovery.
	pub(super) discovered_services:Arc<RwLock<HashSet<String>>>,
}

impl Struct {

	/// Build the reporter with empty counters, a 100 health score and a 30s
	/// discovery interval; the IPC server handle is attached later by
	/// `Reporter::Set::Server`.
	pub fn Fn(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Creating IPC status reporter");

		Self {
			discovered_services:Arc::new(RwLock::new(HashSet::new())),

			error_count:Arc::new(AtomicU32::new(0)),

			health_monitor:Arc::new(Mutex::new(HealthMonitor {
				health_score:100.0,
				issues_detected:Vec::new(),
				last_health_check:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				recovery_attempts:0,
			})),

			ipc_server:None,

			performance_metrics:Arc::new(Mutex::new(PerformanceMetrics {
				average_latency_ms:0.0,
				compression_ratio:1.0,
				connection_pool_utilization:0.0,
				cpu_usage_percent:0.0,
				last_update:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				memory_usage_mb:0.0,
				messages_per_second:0.0,
				peak_latency_ms:0.0,
			})),

			runtime,

			service_registry:Arc::new(RwLock::new(ServiceRegistry {
				discovery_interval:30000,
				last_discovery:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				services:HashMap::new(),
			})),

			start_time:SystemTime::now(),

			status_history:Arc::new(Mutex::new(Vec::new())),
		}
	}
}
