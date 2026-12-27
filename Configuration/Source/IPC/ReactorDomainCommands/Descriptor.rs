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
//!   method string or `None` when unsupported. The table's strict ascending
//!   order, `wire == channel.AsStr()` agreement and lane derivation from
//!   `channel.Priority()` are asserted by const evaluation in `All.rs`.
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

pub mod ArgKind;

pub mod ArgSource;

pub mod ArgSpec;

pub mod CancelPolicy;

pub mod CommandDescriptor;

pub mod Context;

pub mod Find;

pub mod Lane;

pub mod ResultKind;
