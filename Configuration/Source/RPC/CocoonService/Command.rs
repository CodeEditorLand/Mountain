//! # LibraryMountain::RPC::CocoonService::Command: command handlers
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
//! - Declares the command domain children: `ExecuteContributedCommand`,
//!   `RegisterCommand` and `UnregisterCommand`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own command
//!   registration and execution.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteContributedCommand handler: dispatches a command contributed by an
/// extension.
pub mod ExecuteContributedCommand;

/// RegisterCommand handler: registers a command contributed by an extension.
pub mod RegisterCommand;

/// UnregisterCommand handler: removes a previously registered command.
pub mod UnregisterCommand;
