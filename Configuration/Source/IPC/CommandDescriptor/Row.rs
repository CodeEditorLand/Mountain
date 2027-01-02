//! # LibraryMountain::IPC::CommandDescriptor::Row: authored source row for one command
//!
//! ## Contract
//!
//! - `CommandDescriptorRow` (projected from `Common::IPC::Descriptor`
//!   `CommandSpec` rows by `FileRows`/`DomainRows`) carries only the irreducible per-command policy:
//!   the `Common::IPC::Channel::Enum` variant that owns the wire string and
//!   scheduler lane, the declared argument specs, the human-readable result
//!   layout, the existing handler or router target, the stable capability id,
//!   the runtime context the native implementation needs and the observable
//!   routing contract.
//! - `wire`, `lane`, `result`, `cancel`, `feature_gate` and `fallback` are
//!   never authored per row; `Expand::Row_Of` derives them at compile time from
//!   the canonical channel table and the slice gate.
//!
//! ## Limits
//!
//! - A source row is not a dispatchable descriptor by itself; only the `Expand`
//!   projection produces `CommandDescriptor::Struct` values.
//! - The capability id stays an authored `'static` string because a dotted wire
//!   cannot be built in const code without allocation; `Expand::Valid`
//!   const-evaluates its naming policy against the channel wire.

/// One projected command source row.
#[derive(Clone, Copy, Debug)]
pub struct CommandDescriptorRow {
	/// Common channel variant for the command; owns the wire and lane.
	pub channel: Common::IPC::Channel::Enum,

	/// Declared arguments in decode order.
	pub args: &'static [ArgSpec::ArgumentSpec],

	/// Human-readable result layout.
	pub result_layout: &'static str,

	/// Existing handler or router that owns the command.
	pub target: &'static str,

	/// Stable capability id required by the native implementation.
	pub capability: &'static str,

	/// Runtime handles the native implementation needs.
	pub context: Context::CommandDescriptorContext,

	/// Observable routing contract of the command.
	pub contract: Reactor::Routing::Contract::Contract,
}

use super::{ArgSpec, Context};