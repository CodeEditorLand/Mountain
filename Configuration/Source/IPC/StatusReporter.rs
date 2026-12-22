//! # LibraryMountain::IPC::StatusReporter: IPC status observability
//!
//! ## Contract
//!
//! - Declares the `Command` namespace (one Tauri command per child file,
//!   including nested `Start::{Discovery, Report}` and `Status`) and the wire
//!   and state modules `ComprehensiveStatusReport`, `ConnectionStatus`,
//!   `HealthIssue`, `HealthIssueType`, `HealthMonitor`,
//!   `InitializeStatusReporter`, `IPCStatusReport`, `MessageStats`,
//!   `PerformanceMetrics`, `Reporter`, `ServiceInfo`, `ServiceMetrics`,
//!   `ServiceRegistry`, `ServiceStatus` and `SeverityLevel`.
//! - `MUST` keep the `mountain_*` command names because Sky invokes them by
//!   that wire name.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its surface.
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
