//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::Environment: environment, proxy and platform handlers
//!
//! Router for the environment, proxy and platform handlers; each child owns
//! one handler.

#[path = "GetEnvironmentPaths.rs"]
pub mod GetEnvironmentPaths;

#[path = "ResolveProxy.rs"]
pub mod ResolveProxy;

#[path = "GetWebSocketConfig.rs"]
pub mod GetWebSocketConfig;

#[path = "HasWSLFeatureInstalled.rs"]
pub mod HasWSLFeatureInstalled;

#[path = "IsRunningUnderARM64Translation.rs"]
pub mod IsRunningUnderARM64Translation;

#[path = "GetColorScheme.rs"]
pub mod GetColorScheme;
