//! # LibraryMountain::IPC::Common: shared IPC abstractions
//!
//! ## Contract
//!
//! - Declares the shared IPC concepts: `ConnectionStatus`, `HealthStatus`,
//!   `MessageType`, `PerformanceMetrics` and `ServiceInfo`.
//! - `MUST NOT` re-export a child; callers spell the full path
//!   (`IPC::Common::HealthStatus::Struct`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their concepts.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ConnectionStatus;

pub mod HealthStatus;

pub mod MessageType;

pub mod PerformanceMetrics;

pub mod ServiceInfo;
