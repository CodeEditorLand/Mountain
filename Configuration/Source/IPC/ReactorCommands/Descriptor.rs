//! # LibraryMountain::IPC::ReactorCommands::Descriptor: runtime command metadata
//!
//! ## Contract
//!
//! - `CommandDescriptor::Struct` declares one command's wire string, Common
//!   channel variant, argument specs, result encoding/layout, scheduling lane,
//!   cancellation policy, executing handler target and feature gate.
//! - `All::Fn()` is the static descriptor table; `Find::Fn(wire)` returns the
//!   descriptor for a wire method string or `None` when unsupported.
//!
//! ## Limits
//!
//! - The table is immutable after first access; descriptors are process-wide.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod All;

pub mod ArgKind;

pub mod ArgSource;

pub mod ArgSpec;

pub mod CancelPolicy;

pub mod CommandDescriptor;

pub mod Find;

pub mod Lane;

pub mod ResultKind;
