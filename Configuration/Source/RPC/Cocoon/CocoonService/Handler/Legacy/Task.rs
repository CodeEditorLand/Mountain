//! # LibraryMountain::RPC::Cocoon::CocoonService::Task: task handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `ExecuteTask` and `TerminateTask` are
//!   retained as legacy reference only (their `//! ## Legacy` header keeps them
//!   out of `SkyChannels.ts` `EmittedFrom`; the dead `sky://task/execute` and
//!   `sky://task/terminate` wires were removed from the SkyEvent table and Sky
//!   listeners); `RegisterTaskProvider` was removed with the other unreachable
//!   typed handlers.
//!
//! ## Contract
//!
//! - Declares the two task-domain handler modules: `ExecuteTask` and
//!   `TerminateTask`.
//! - `MUST` expose each handler only through its child module (mechanism: `pub
//!   mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ExecuteTask` and `TerminateTask`
//!   own task execution and termination.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteTask handler: executes a registered task.
pub mod ExecuteTask;

/// TerminateTask handler: terminates a running task.
pub mod TerminateTask;
