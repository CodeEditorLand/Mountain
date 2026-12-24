//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::System: system-state handlers and host probes
//!
//! Router for the system-state handlers and host probes; each child owns one
//! handler or probe group.

#[path = "GetSystemIdleState.rs"]
pub mod GetSystemIdleState;

#[path = "GetSystemIdleTime.rs"]
pub mod GetSystemIdleTime;

#[path = "OSProperties.rs"]
pub mod OSProperties;

#[path = "OSStatistics.rs"]
pub mod OSStatistics;

/// Host probes: window count, thermal state, admin check, always-on-top flag.
#[path = "HostProbe.rs"]
pub mod HostProbe;
