//! # LibraryMountain::IPC::Common::HealthStatus: health monitoring
//!
//! ## Contract
//!
//! - Declares component-level health tracking with a deterministic
//!   severity-weighted score: `HealthIssue`, `HealthMonitor` and
//!   `SeverityLevel` (Low/Medium/High/Critical).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own health scoring.
//! - `IPC::StatusReporter` keeps its own report shape; this tree is the model
//!   the cocoon health monitor aggregates.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod HealthIssue;

pub mod HealthMonitor;

pub mod SeverityLevel;
