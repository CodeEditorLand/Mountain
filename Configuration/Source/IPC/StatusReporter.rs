//! # Mountain::IPC::StatusReporter: IPC status observability
//!
//! ## What this is
//!
//! Mountain-side observability for the Wind ↔ Mountain bridge: per-channel
//! message counters, latency, queue depth and host resource samples aggregated
//! into a health score and discovery snapshot emitted to Sky on an interval.
//! It declares the wire shapes (`IPCStatusReport`, `HealthMonitor`,
//! `ServiceRegistry`, `ComprehensiveStatusReport`, `ConnectionStatus`,
//! `HealthIssue`, `HealthIssueType`, `MessageStats`, `PerformanceMetrics`,
//! `ServiceInfo`, `ServiceMetrics`, `ServiceStatus`, `SeverityLevel`), the
//! shared `Reporter` state, `InitializeStatusReporter` and `Command` (one Tauri
//! command per file, item names kept as `mountain_*` because Sky invokes them).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   surface.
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
