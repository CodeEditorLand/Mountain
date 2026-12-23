//! # LibraryMountain::RPC::CocoonService::Task: task handlers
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
//! - Declares the three task-domain handler modules: `ExecuteTask`,
//!   `RegisterTaskProvider` and `TerminateTask`.
//! - `MUST` expose each handler only through its child module (mechanism: `pub
//!   mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ExecuteTask`,
//!   `RegisterTaskProvider` and `TerminateTask` own task execution, provider
//!   registration and termination.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteTask handler: executes a registered task.
pub mod ExecuteTask;

/// RegisterTaskProvider handler: registers a task provider with the
/// environment.
pub mod RegisterTaskProvider;

/// TerminateTask handler: terminates a running task.
pub mod TerminateTask;
