//! # LibraryMountain::IPC::Common::ServiceInfo: service discovery and information
//!
//! ## Contract
//!
//! - Declares the service records Mountain tracks: `ServiceState` (Running /
//!   Degraded / Stopped / Error / Starting / ShuttingDown),
//!   `ServicePerformance` (request/error counters + rolling mean latency),
//!   `ServiceEndpoint` (protocol/host/port + UDS path), `ServiceInfo`
//!   (descriptor) and `ServiceRegistry` (map keyed by service name).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the records.
//! - No consumer outside `IPC::Common` today; the gRPC and Tauri IPC dispatch
//!   paths do not route through this registry.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ServiceEndpoint;

pub mod ServiceInfo;

pub mod ServicePerformance;

pub mod ServiceRegistry;

pub mod ServiceState;
