//! # IPC Status Reporter
//!
//! ## What this is
//!
//! Mountain-side observability for the Wind <-> Mountain bridge: per-channel
//! message counters, latency, queue depth and host resource samples,
//! aggregated into a health score and a service-discovery snapshot, emitted to
//! Sky on a configurable interval.
//!
//! ## Layout
//!
//! - The wire shapes Sky deserialises: one `Struct` / `Enum` per file
//!   (`IPCStatusReport.rs`, `HealthMonitor.rs`, `ServiceRegistry.rs`, ...).
//! - `Reporter::Struct` and its relations under `Reporter/` - the shared state
//!   and every operation on it.
//! - `Command/` - one Tauri command entry per file. The file takes the domain
//!   name; the item keeps its `mountain_*` spelling, because that identifier is
//!   the name Sky invokes.
//! - `InitializeStatusReporter.rs` - the bootstrap
//!   `Binary/Register/StatusReporterRegister.rs` calls.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Command {

	pub mod AttemptRecovery;

	pub mod ComprehensiveStatus;

	pub mod DiscoverServices;

	pub mod HealthCheck;

	pub mod HealthStatus;

	pub mod History;

	pub mod PerformanceMetrics;

	pub mod ServiceInfo;

	pub mod ServiceRegistry;

	pub mod Start {
		pub mod Discovery;

		pub mod Report;
	}

	pub mod Status;
}

pub mod ComprehensiveStatusReport;

pub mod ConnectionStatus;

pub mod HealthIssue;

pub mod HealthIssueType;

pub mod HealthMonitor;

pub mod InitializeStatusReporter;

pub mod IPCStatusReport;

pub mod MessageStats;

pub mod PerformanceMetrics;

pub mod Reporter;

pub mod ServiceInfo;

pub mod ServiceMetrics;

pub mod ServiceRegistry;

pub mod ServiceStatus;

pub mod SeverityLevel;
