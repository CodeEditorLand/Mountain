//! # Mountain::IPC::Common::ServiceInfo: service discovery and information
//!
//! ## What this is
//!
//! Tracks every service Mountain talks to: lifecycle state, performance
//! counters, dependency graph and optional endpoint, used by the in-process
//! registry for health-based routing. It declares `ServiceState` (Running /
//! Degraded / Stopped / Error / Starting / ShuttingDown),
//! `ServicePerformance` (request/error counters + rolling mean latency),
//! `ServiceEndpoint` (protocol/host/port + UDS path), `ServiceInfo`
//! (descriptor) and `ServiceRegistry` (map keyed by service name). Zero callers
//! as of 2026-05-02; pending wire-up from the gRPC and Tauri IPC dispatch hot
//! paths.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   records.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ServiceEndpoint;

pub mod ServiceInfo;

pub mod ServicePerformance;

pub mod ServiceRegistry;

pub mod ServiceState;
