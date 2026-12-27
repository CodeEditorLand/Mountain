//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::Timings: handshake and health timings
//!
//! Router for the handshake retry, timeout and health-check timings; each
//! child owns one constant.

/// Initial handshake retry delay.
#[path = "gRPCConnectInitialMilliseconds.rs"]
pub mod gRPCConnectInitialMilliseconds;

/// Maximum handshake retry delay.
#[path = "gRPCConnectMaxDelayMilliseconds.rs"]
pub mod gRPCConnectMaxDelayMilliseconds;

/// Total handshake retry budget.
#[path = "gRPCConnectBudgetMilliseconds.rs"]
pub mod gRPCConnectBudgetMilliseconds;

/// Timeout for the extension-host handshake.
#[path = "HandshakeTimeoutMilliseconds.rs"]
pub mod HandshakeTimeoutMilliseconds;

/// Interval between Cocoon health checks.
#[path = "HealthCheckIntervalSeconds.rs"]
pub mod HealthCheckIntervalSeconds;
