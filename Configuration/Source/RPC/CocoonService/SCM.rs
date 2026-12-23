//! # LibraryMountain::RPC::CocoonService::SCM: source-control handlers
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
//! - `MUST` delegate each source-control RPC entry to its child module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `GitExec`, `RegisterSCMProvider`
//!   and `UpdateSCMGroup` own the SCM operations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GitExec handler: executes a git command on behalf of an extension.
pub mod GitExec;

/// RegisterSCMProvider handler: registers an SCM provider.
pub mod RegisterSCMProvider;

/// UpdateSCMGroup handler: updates the resource groups of an SCM provider.
pub mod UpdateSCMGroup;
