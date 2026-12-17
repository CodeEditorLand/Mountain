//! # Mountain::IPC::Common::HealthStatus: health monitoring
//!
//! ## What this is
//!
//! Component-level health tracking for IPC subsystems with a deterministic
//! severity-weighted score; it declares `HealthIssue`, `HealthMonitor` and
//! `SeverityLevel` (Low/Medium/High/Critical). Zero callers as of 2026-05-02;
//! `IPC::StatusReporter` defines its own shapes and the two should converge.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own health
//!   scoring.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod HealthIssue;

pub mod HealthMonitor;

pub mod SeverityLevel;
