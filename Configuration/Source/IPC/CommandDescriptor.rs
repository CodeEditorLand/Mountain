//! # LibraryMountain::IPC::CommandDescriptor: canonical runtime command descriptor owner
//!
//! ## Contract
//!
//! - One owner for every descriptor-backed IPC command, file and non-file:
//!   `Row::CommandDescriptorRow` is the projected source row, `Expand` projects
//!   it at compile time into `CommandDescriptor::Struct`, `All::File::Fn()` and
//!   `All::Domain::Fn()` expose the two feature-gated slices in strict
//!   ascending wire order, and `Find::Fn(wire)` binary-searches the compiled
//!   slices.
//! - `FileRows::ROWS` (`ReactorCommands`) is the generated projection of the
//!   twelve `file:*` `Common::IPC::Descriptor` `CommandSpec` rows;
//!   `DomainRows::ROWS` (`ReactorDomainCommands`) is the generated projection
//!   of the 158 non-file rows. Both carry only irreducible policy: channel,
//!   arguments, result layout, target, capability, runtime context and routing
//!   contract; `wire`, `lane`, `result`, `feature_gate`, `cancel` and `fallback`
//!   are derived from `Common::IPC::Channel` and the slice gate at compile time.
//! - `Expand::Valid` const-evaluates order, metadata, argument shape and the
//!   capability naming policy (file verb shortenings for the file slice, dotted
//!   wire for the domain slice).
//!
//! ## Limits
//!
//! - Metadata only; handler behavior, decoding and dispatch stay with the
//!   canonical `IPC::CommandRuntime` owner.
//! - A slice is compiled only with its Cargo feature (`ReactorCommands` /
//!   `ReactorDomainCommands`); `All::File::Fn()` / `All::Domain::Fn()` expose
//!   only compiled slices.

pub mod All;

pub mod CommandDescriptor;

pub mod ContainerGraph;

pub mod Context;

pub mod DomainRows;

pub mod Expand;

pub mod FileRows;

pub mod Find;

pub mod Row;

pub use crate::IPC::ReactorDescriptor::{
	ArgKind,
	ArgSource,
	ArgSpec,
	CancelPolicy,
	Lane,
	ResultKind,
};
