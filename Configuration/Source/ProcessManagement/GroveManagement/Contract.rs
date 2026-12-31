//! # LibraryMountain::ProcessManagement::GroveManagement::Contract: Grove constants

use crate::dev_log;

/// Default gRPC port for the Grove host server.
pub const GrovegRPCPort: u16 = 50053;

/// Default listen address for the Grove host server.
pub const GroveListenAddress: &str = "127.0.0.1:50053";

/// Interval between Grove health checks (seconds).
pub const HealthCheckIntervalSeconds: u64 = 10;

/// Initial backoff for Grove restart (milliseconds).
pub const InitialRestartBackoffMs: u64 = 1000;

/// Maximum backoff for Grove restart (milliseconds).
pub const MaxRestartBackoffMs: u64 = 16000;

/// Maximum restart attempts for Grove.
pub const MaxRestartAttempts: u32 = 5;

/// Restart window for Grove (seconds).
pub const RestartWindowSeconds: u64 = 300;

/// Grove binary name.
pub const GroveBinaryName: &str = "Grove";

/// Grove host mode verb.
pub const GroveHostVerb: &str = "Host";

/// Mountain gRPC port (for Grove to connect to Mountain).
pub const MountainGRPCPort: u16 = 50051;
