//! # Mountain::RPC::CocoonService::Output: output-channel handlers
//!
//! ## What this is
//!
//! Output-channel domain handlers for `CocoonService`: `AppendOutput`,
//! `ClearOutput`, `CreateOutputChannel`, `DisposeOutput` and `ShowOutput`,
//! each forwarding a `sky://output/<verb>` event to Sky.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   forwarding.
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
