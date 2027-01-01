//! # LibraryMountain::IPC::StatusReporter::Reporter: shared reporter state
//!
//! ## Contract
//!
//! - Declares the relation modules under `Reporter` (`Alert`, `Attempt`,
//!   `Check`, `Clone`, `Discover`, `Emit`, `Generate`, `Read`, `Record`, `Set`,
//!   `Start`, `Update`) and the shared state `StatusReporterReporter`.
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

pub mod Alert;

pub mod Attempt;

pub mod Check;

pub mod Clone;

pub mod Discover;

pub mod Emit;

pub mod Generate;

pub mod Read;

pub mod Set;

pub mod Start;

pub mod Update;

pub mod Fn;

/// Shared `IPC` status aggregator handed to the `mountain_*` status commands.
pub struct StatusReporterReporter {

	/// Application runtime used to reach the Tauri application handle.
	pub(super) runtime:Arc<ApplicationRunTime>,

	/// Attached IPC server handle; `None` until `Reporter::Set::Server`
	/// writes it.
	pub(super) ipc_server:
		Option<Arc<crate::IPC::TauriIPCServer::Server::TauriIPCServer::ServerTauriIPCServer>>,

	/// Generated reports, oldest first, capped at 100 by
	/// `Reporter::Generate::Report`.
	pub(super) status_history:Arc<Mutex<Vec<IPCStatusReport>>>,

	/// Wall-clock milliseconds since the Unix epoch when the reporter started;
	/// every uptime is measured from this `Hosted::Time` reading.
	pub(super) start_time:u64,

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
	pub(super) discovered_services:Arc<RwLock<BBTreeSet<String>>>,
}

use std::sync::{Arc, Mutex, atomic::AtomicU32};

use tokio::sync::RwLock;

use crate::{
	IPC::StatusReporter::{
		HealthMonitor::HealthHealthMonitorRow as HealthMonitor,
		IPCStatusReport::ReportIPCStatusReport as IPCStatusReport,
		PerformanceMetrics::ReportPerformanceMetricsRow as PerformanceMetrics,
		ServiceRegistry::HealthServiceRegistryRow as ServiceRegistry,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
