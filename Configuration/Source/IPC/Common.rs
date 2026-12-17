//! # Mountain::IPC::Common: shared IPC abstractions
//!
//! ## What this is
//!
//! Shared IPC abstractions used across `IPC/`: `ConnectionStatus`,
//! `HealthStatus`, `MessageType`, `PerformanceMetrics` and `ServiceInfo`; each
//! submodule owns one concept and callers spell the full path
//! (`IPC::Common::HealthStatus::Foo`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   concepts.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ConnectionStatus;

pub mod HealthStatus;

pub mod MessageType;

pub mod PerformanceMetrics;

pub mod ServiceInfo;
