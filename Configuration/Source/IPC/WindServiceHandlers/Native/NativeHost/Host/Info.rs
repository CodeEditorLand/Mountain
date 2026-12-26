//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info: host information handlers
//!
//! ## Contract
//!
//! - `MUST` declare the host information handlers: `GetColorScheme`,
//!   `GetEnvironmentPaths`, `GetSystemIdleState`, `GetSystemIdleTime`,
//!   `GetWebSocketConfig`, `HasWSLFeatureInstalled`,
//!   `IsRunningUnderARM64Translation`, `OSProperties`, `OSStatistics`,
//!   `ResolveProxy` and `HostProbe`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! ## Categories
//!
//! - `Environment` groups environment, proxy and platform handlers:
//!   `GetEnvironmentPaths`, `ResolveProxy`, `GetWebSocketConfig`,
//!   `HasWSLFeatureInstalled`, `IsRunningUnderARM64Translation` and
//!   `GetColorScheme`.
//! - `System` groups system-state handlers and host probes:
//!   `GetSystemIdleState`, `GetSystemIdleTime`, `OSProperties`, `OSStatistics`
//!   and `HostProbe`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Info::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Environment;

pub mod System;

pub use Environment::*;

pub use System::*;
