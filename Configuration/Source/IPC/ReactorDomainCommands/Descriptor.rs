//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor: runtime non-file command metadata
//!
//! ## Contract
//!
//! - `CommandDescriptor::Struct` declares one non-file command's wire string,
//!   Common channel variant, argument specs, result encoding/layout, scheduling
//!   lane, cancellation policy, executing handler target, feature gate,
//!   required capability id, fallback policy and routing contract.
//! - `All::Fn()` is the static descriptor table sorted by wire;
//!   `Find::Fn(wire)` binary-searches it and returns the descriptor for a wire
//!   method string or `None` when unsupported.
//! - The table is not hand-declared row by row: `Rows::ROWS` authors only the
//!   per-command policy (`channel`, `args`, `result_layout`, `target`,
//!   `capability`, `context`, `contract`), and `Expand::All()` derives `wire`
//!   from `channel.AsStr()`, `lane` from `channel.Priority()` and the fixed
//!   `result`/`cancel`/`feature_gate`/`fallback` columns at compile time. The
//!   strict ascending order, capability naming policy and argument-shape
//!   invariants are const-evaluated by `Expand::Valid` in `All.rs`.
//!
//! ## Limits
//!
//! - The table is immutable after first access; descriptors are process-wide.
//! - Capability ids and fallback policies are metadata only; `Plan::Current`
//!   resolves them against the available implementation set and
//!   `Dispatch::TryWithPlan` enforces the chosen route before decoding.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod All;

pub use crate::IPC::ReactorDescriptor::{

	ArgKind,

	ArgSource,

	ArgSpec,

	CancelPolicy,

	Lane,

	ResultKind,
};

pub mod CommandDescriptor;

pub mod Context;

pub mod Expand;

pub mod Find;

pub mod Row;

pub mod Rows;
