//! # ReactorDescriptor: shared vocabulary for Mountain reactor command descriptors
//!
//! ## Contract
//!
//! - Owns the argument vocabulary (`ArgKind`, `ArgSource`, `ArgSpec`), the
//!   scheduling/result/cancellation vocabulary (`Lane`, `ResultKind`,
//!   `CancelPolicy`), the raw argument reader (`Argument`) and the descriptor
//!   validation policy (`Validate`).
//! - `IPC::CommandRuntime` and `IPC::CommandDescriptor` consume these modules;
//!   the family-specific rows, commands and dispatch live in `CommandRuntime`.
//!
//! ## Limits
//!
//! - No family-specific row, command, decoder or dispatch policy lives here.

pub mod ArgKind;

pub mod ArgSource;

pub mod ArgSpec;

pub mod Argument;

pub mod CancelPolicy;

pub mod Lane;

pub mod ResultKind;

pub mod Validate;
