//! # LibraryMountain::RPC::CocoonService::Debug: debug-session handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - Declares `RegisterDebugAdapter`, `StartDebugging` and `StopDebugging`, the
//!   three debug-domain `CocoonService` handler modules.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own debug sessions.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Registers a Cocoon debug adapter and announces it on `sky://debug/register`.
pub mod RegisterDebugAdapter;

/// Starts a debug session and emits `sky://debug/start`.
pub mod StartDebugging;

/// Ends a debug session and emits `sky://debug/sessionEnd`.
pub mod StopDebugging;
