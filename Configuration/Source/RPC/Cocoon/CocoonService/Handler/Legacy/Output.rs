//! # LibraryMountain::RPC::Cocoon::CocoonService::Output: output-channel handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - Declares `AppendOutput`, `ClearOutput`, `CreateOutputChannel`,
//!   `DisposeOutput` and `ShowOutput`, one module per output-channel RPC.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `AppendOutput`, `ClearOutput`,
//!   `CreateOutputChannel`, `DisposeOutput` and `ShowOutput` own the handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// AppendOutput handler: appends text to an output channel.
pub mod AppendOutput;

/// ClearOutput handler: clears all text from an output channel.
pub mod ClearOutput;

/// CreateOutputChannel handler: creates a new output channel.
pub mod CreateOutputChannel;

/// DisposeOutput handler: disposes an output channel.
pub mod DisposeOutput;

/// ShowOutput handler: reveals an output channel in the UI.
pub mod ShowOutput;
