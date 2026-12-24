//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::Timings: handshake and health timings
//!
//! Router for the handshake retry, timeout and health-check timings; each
//! child owns one constant.

/// Initial handshake retry delay.
#[path = "GRPCConnectInitialMilliseconds.rs"]
pub mod GRPCConnectInitialMilliseconds;

/// Maximum handshake retry delay.
#[path = "GRPCConnectMaxDelayMilliseconds.rs"]
pub mod GRPCConnectMaxDelayMilliseconds;

/// Total handshake retry budget.
#[path = "GRPCConnectBudgetMilliseconds.rs"]
pub mod GRPCConnectBudgetMilliseconds;

/// Timeout for the extension-host handshake.
#[path = "HandshakeTimeoutMilliseconds.rs"]
pub mod HandshakeTimeoutMilliseconds;

/// Interval between Cocoon health checks.
#[path = "HealthCheckIntervalSeconds.rs"]
pub mod HealthCheckIntervalSeconds;
