//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power: OS power probes, snapshot and monitor
//!
//! ## Contract
//!
//! - `Probes`: OS idle/battery/thermal/lock probes
//!   (`SystemIdleSeconds::Fn`, `IsOnBatteryPower::Fn`,
//!   `CurrentThermalState::Fn`, `IsScreenLocked::Fn`).
//! - `PowerSnapshot::Struct`: last observed battery/lock/thermal state.
//! - `PowerNotify`: process-wide suspend/resume notification
//!   (`Register::Fn`, `Take::Fn`).
//! - `PublishPowerSnapshot::Fn`: emits changed power events to the extension
//!   host and stores the snapshot in `MainThread.Services.PowerState`.
//! - `MonitorPowerEvents::Fn`: polls the OS power state every 5 s and
//!   publishes changes.
//! - `EnsurePowerMonitor::Fn`: starts the monitor once for the process.
//! - `NotifySpeedLimit::Fn`: sends `ExtHostPower$onDidChangeSpeedLimit`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// OS power probes.
pub mod Probes;

/// Last observed power state.
pub mod PowerSnapshot;

/// Suspend/resume notification registration.
pub mod PowerNotify;

/// Publishes changed power state to the extension host.
pub mod PublishPowerSnapshot;

/// Polls the OS power state until the process exits.
pub mod MonitorPowerEvents;

/// Starts the power monitor once for the process.
pub mod EnsurePowerMonitor;

/// Sends `ExtHostPower$onDidChangeSpeedLimit`.
pub mod NotifySpeedLimit;
