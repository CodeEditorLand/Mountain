//! # LibraryMountain::RPC::CocoonService::SCM: source-control handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `RegisterSCMProvider` and
//!   `UpdateSCMGroup` are retained because the generated `SkyChannels.ts`
//!   `EmittedFrom` lists them (Maintain's `SkyChannels_Coverage` asserts every
//!   listed path exists); `GitExec` was removed with the other unreachable
//!   typed handlers.
//!
//! ## Contract
//!
//! - `MUST` delegate each source-control RPC entry to its child module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `RegisterSCMProvider` and
//!   `UpdateSCMGroup` own the SCM operations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// RegisterSCMProvider handler: registers an SCM provider.
pub mod RegisterSCMProvider;

/// UpdateSCMGroup handler: updates the resource groups of an SCM provider.
pub mod UpdateSCMGroup;
